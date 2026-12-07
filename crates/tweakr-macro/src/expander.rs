//! Snippet expander: a low-level keyboard hook watches what is typed and, when
//! a trigger is complete, a worker thread erases it and inserts the snippet.
//!
//! - The hook only reads keys (it never delays them), so typing stays fast.
//!   Text is read in the foreground window's layout, dead keys included.
//! - Short single-line text is typed with one SendInput call, which Windows
//!   never mixes with keys the user presses at the same moment. Other text is
//!   pasted, and the clipboard is put back afterwards.
//! - Backspace right after an expansion undoes it and brings the trigger back.
//! - Keys pressed while an expansion is on its way are held and sent right
//!   after it, in order, so they never land in the middle of it.
//! - Keys and clicks sent by Tweakr (or any other program) are ignored.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tweakr_core::snippets::{
    Method, Part, Snippet, Typed, Values, caret_len, method, normalize_app, parse, render, uses_clipboard,
};
use windows::Win32::Foundation::{CloseHandle, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetCurrentThreadId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, INPUT};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED,
    LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_MBUTTONDOWN, WM_QUIT,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_USER, WM_XBUTTONDOWN,
};
use windows::core::PWSTR;

use crate::compose::{Composer, Translation};
use crate::keys;
use crate::win::{key_input, pid_of, pressed, send, translate, unicode_input};

const VK_BACK: u16 = 0x08;
const VK_RETURN: u16 = 0x0D;
const VK_CAPITAL: u16 = 0x14;
const VK_LEFT: u16 = 0x25;
const VK_RIGHT: u16 = 0x27;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_V: u16 = 0x56;

// =====================================================================
//  Public API
// =====================================================================

/// Replaces the snippets the expander watches for and returns whether the
/// keyboard hook is running (always true for an empty list).
///
/// The hook is installed again on every call: Windows silently removes a
/// low-level hook that once answered too slowly, and this brings it back.
pub fn set(snippets: Vec<Snippet>, excluded_apps: BTreeSet<String>) -> bool {
    let mut thread = THREAD.lock().unwrap();
    if let Some((tid, handle)) = thread.take() {
        // the thread created its queue before reporting, so the post can't be lost
        if unsafe { PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0)) }.is_ok() {
            let _ = handle.join();
        }
    }
    if snippets.is_empty() {
        return true;
    }
    worker(); // started once, before the first trigger can be typed
    let (tx, rx) = mpsc::channel();
    let handle = std::thread::spawn(move || unsafe {
        let typed = Typed::new(snippets.iter().map(|s| s.trigger.as_str()));
        CTX.with(|c| {
            *c.borrow_mut() = Some(Ctx {
                typed,
                snippets: snippets
                    .into_iter()
                    .map(|s| Entry {
                        parts: parse(&s.text),
                        trigger: s.trigger,
                    })
                    .collect(),
                excluded: excluded_apps,
                composer: Composer::default(),
                caps: GetKeyState(VK_CAPITAL as i32) & 1 == 1,
                caps_down: false,
                pid: GetCurrentProcessId(),
                window: None,
                blocked: false,
            })
        });
        let hinst: Option<HINSTANCE> = GetModuleHandleW(None).ok().map(Into::into);
        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_proc), hinst, 0);
        let ms = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hinst, 0);
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let ok = kb.is_ok() && ms.is_ok();
        let _ = tx.send(ok.then(|| GetCurrentThreadId()));
        if ok {
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
        }
        if let Ok(h) = kb {
            let _ = UnhookWindowsHookEx(h);
        }
        if let Ok(h) = ms {
            let _ = UnhookWindowsHookEx(h);
        }
        CTX.with(|c| c.borrow_mut().take());
    });
    match rx.recv() {
        Ok(Some(tid)) => {
            *thread = Some((tid, handle));
            true
        }
        _ => {
            let _ = handle.join();
            eprintln!("snippets: could not install the keyboard hook");
            false
        }
    }
}

// =====================================================================
//  Hook
// =====================================================================

static THREAD: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);

/// Counts the user's key presses and clicks. An expansion can be undone only
/// while nothing happened after it.
static INPUT_GEN: AtomicU64 = AtomicU64::new(0);
/// `INPUT_GEN` of the trigger whose expansion can be undone now (`NO_UNDO` = none).
static UNDO_GEN: AtomicU64 = AtomicU64::new(NO_UNDO);
const NO_UNDO: u64 = u64::MAX;

/// True from a trigger until its expansion was sent: keys pressed meanwhile are held.
static PENDING: AtomicBool = AtomicBool::new(false);
/// Keys held while `PENDING`; read and written only with this lock taken.
static HELD: Mutex<Held> = Mutex::new(Held {
    keys: Vec::new(),
    since: None,
});
/// A stuck expansion (e.g. a program that never answers for the clipboard)
/// stops holding keys after this long.
const HOLD_LIMIT: Duration = Duration::from_millis(1500);

struct Held {
    keys: Vec<HeldKey>,
    since: Option<Instant>,
}

enum HeldKey {
    Text(String),
    Key { vk: u16, extended: bool },
}

/// Starts holding keys (the hook calls it right before submitting a job).
fn start_holding() {
    let mut h = HELD.lock().unwrap();
    h.since = Some(Instant::now());
    PENDING.store(true, Ordering::SeqCst);
}

/// Holds `key` when an expansion is on its way; true means it was held and
/// must be swallowed. `None` holds nothing but still swallows (a dead key).
fn hold(key: Option<HeldKey>) -> bool {
    let mut h = HELD.lock().unwrap();
    if !PENDING.load(Ordering::SeqCst) {
        return false;
    }
    if h.since.is_some_and(|t| t.elapsed() > HOLD_LIMIT) {
        // give up waiting: send what was held from another thread and let keys through
        PENDING.store(false, Ordering::SeqCst);
        h.since = None;
        let keys = std::mem::take(&mut h.keys);
        std::thread::spawn(move || replay(keys));
        return false;
    }
    h.keys.extend(key);
    true
}

/// Stops holding keys and sends the held ones (the worker calls it once the
/// expansion was sent).
fn release_held() {
    let keys = {
        let mut h = HELD.lock().unwrap();
        PENDING.store(false, Ordering::SeqCst);
        h.since = None;
        std::mem::take(&mut h.keys)
    };
    replay(keys);
}

fn replay(keys: Vec<HeldKey>) {
    if keys.is_empty() {
        return;
    }
    let mut inputs = Vec::new();
    for k in keys {
        match k {
            HeldKey::Text(t) => type_text(&t, &mut inputs),
            HeldKey::Key { vk, extended } => tap(vk, extended, 1, &mut inputs),
        }
    }
    send(&inputs);
}

struct Entry {
    trigger: String,
    parts: Vec<Part>,
}

struct Ctx {
    typed: Typed,
    snippets: Vec<Entry>,
    excluded: BTreeSet<String>,
    composer: Composer,
    caps: bool,
    /// CapsLock is held: its auto-repeat must not toggle `caps` again.
    caps_down: bool,
    pid: u32,
    /// Foreground window the typed characters belong to.
    window: Option<isize>,
    /// The foreground window is Tweakr itself or an excluded app.
    blocked: bool,
}

thread_local! {
    // Hooks run on the thread that installed them, so the state lives there.
    static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
}

unsafe extern "system" fn kb_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        let msg = wp.0 as u32;
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        if k.flags.0 & LLKHF_INJECTED.0 == 0 && (down || up) {
            let swallow = CTX.with(|c| c.borrow_mut().as_mut().is_some_and(|ctx| on_key(ctx, k, up)));
            if swallow {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

unsafe extern "system" fn mouse_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let m = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) };
        let click = matches!(
            wp.0 as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
        );
        if click && m.flags & LLMHF_INJECTED == 0 {
            // a click may move the caret: what was typed no longer leads to it
            INPUT_GEN.fetch_add(1, Ordering::SeqCst);
            CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    ctx.typed.clear();
                    ctx.composer = Composer::default();
                }
            });
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// Lowercase executable name of the window's process, e.g. "keepass.exe".
fn exe_of(hwnd: HWND) -> String {
    let pid = pid_of(hwnd);
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return String::new();
        };
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = CloseHandle(h);
        if ok {
            normalize_app(&String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            String::new()
        }
    }
}

/// Starts over when the foreground window changes. True when snippets may
/// expand in it.
fn follow_window(ctx: &mut Ctx) -> bool {
    let hwnd = unsafe { GetForegroundWindow() };
    if ctx.window != Some(hwnd.0 as isize) {
        ctx.window = Some(hwnd.0 as isize);
        ctx.typed.clear();
        ctx.composer = Composer::default();
        // Text typed into Tweakr (e.g. while editing a snippet) never expands.
        ctx.blocked = pid_of(hwnd) == ctx.pid || (!ctx.excluded.is_empty() && ctx.excluded.contains(&exe_of(hwnd)));
    }
    !ctx.blocked
}

/// Handles a key press or release; true swallows it.
fn on_key(ctx: &mut Ctx, k: &KBDLLHOOKSTRUCT, up: bool) -> bool {
    let vk = k.vkCode as u16;
    if vk == VK_CAPITAL {
        // Windows toggles CapsLock once per press, not on auto-repeat
        if up {
            ctx.caps_down = false;
        } else if !ctx.caps_down {
            ctx.caps_down = true;
            ctx.caps = !ctx.caps;
        }
    }
    if up || keys::is_modifier(vk) {
        return false; // Shift for ":" and AltGr for "@" are part of typing
    }
    let now = INPUT_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    if !follow_window(ctx) {
        return false;
    }
    let (ctrl, alt) = (pressed(VK_CONTROL), pressed(VK_MENU));
    let win = pressed(0x5B) || pressed(0x5C);
    if vk == VK_BACK && !ctrl && !alt && !win {
        // Backspace as the very next key after an expansion undoes it.
        if UNDO_GEN
            .compare_exchange(now - 1, NO_UNDO, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            ctx.typed.clear();
            start_holding();
            submit(Job::Undo);
            return true;
        }
        ctx.typed.pop();
        return hold(Some(HeldKey::Key { vk, extended: false }));
    }
    // A shortcut (Ctrl+…, Alt+…, Win+…) is not typing; Ctrl+Alt is AltGr.
    if ctrl != alt || win {
        ctx.typed.clear();
        ctx.composer = Composer::default();
        return false;
    }
    let extended = k.flags.0 & LLKHF_EXTENDED.0 != 0;
    let tr = unsafe { translate(k.vkCode, k.scanCode, ctx.caps) };
    let dead = matches!(tr, Translation::Dead(_));
    let text = match ctx.composer.feed(tr) {
        None if dead => return hold(None), // wait for the next key to know the letter
        Some(t) if !t.chars().any(char::is_control) => t,
        _ => {
            // arrows, Home, Delete, F-keys, Enter, Tab…
            ctx.typed.clear();
            return hold(Some(HeldKey::Key { vk, extended }));
        }
    };
    let hit = ctx.typed.push(&text);
    // decided before this key's own trigger starts holding: that key goes through
    let swallow = hold(Some(HeldKey::Text(text)));
    if let Some(hit) = hit
        && let Some(e) = ctx.snippets.get(hit.index)
    {
        start_holding();
        submit(Job::Expand {
            erase: hit.erase,
            trigger: e.trigger.clone(),
            parts: e.parts.clone(),
            at: now,
        });
    }
    swallow
}

// =====================================================================
//  Worker: erases the trigger and inserts the text
// =====================================================================

enum Job {
    Expand {
        erase: usize,
        trigger: String,
        parts: Vec<Part>,
        at: u64,
    },
    Undo,
}

/// What an undo has to take back.
struct Done {
    trigger: String,
    inserted: usize,
    back: usize,
}

fn worker() -> &'static Mutex<mpsc::Sender<Job>> {
    static WORKER: OnceLock<Mutex<mpsc::Sender<Job>>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            let mut last: Option<Done> = None;
            for job in rx {
                match job {
                    Job::Expand {
                        erase,
                        trigger,
                        parts,
                        at,
                    } => {
                        UNDO_GEN.store(NO_UNDO, Ordering::SeqCst);
                        last = Some(expand(erase, trigger, &parts));
                        // only if the user did nothing while it ran
                        let _ = UNDO_GEN.compare_exchange(NO_UNDO, at, Ordering::SeqCst, Ordering::SeqCst);
                        if INPUT_GEN.load(Ordering::SeqCst) != at {
                            UNDO_GEN.store(NO_UNDO, Ordering::SeqCst);
                        }
                    }
                    Job::Undo => {
                        if let Some(d) = last.take() {
                            undo(&d);
                        }
                    }
                }
                release_held(); // already done after sending; this covers every other path
            }
        });
        Mutex::new(tx)
    })
}

fn submit(job: Job) {
    // only the hook thread sends, so the lock is never contended
    let sent = worker().lock().map(|tx| tx.send(job).is_ok()).unwrap_or(false);
    if !sent {
        release_held(); // never keep holding keys for a job that won't run
    }
}

/// The trigger's last key (with Shift, for instance) may still be held;
/// wait a little so it doesn't change the keys sent.
fn wait_modifiers_released() {
    let until = Instant::now() + Duration::from_millis(500);
    while Instant::now() < until {
        if ![0x10u16, 0x11, 0x12, 0x5B, 0x5C].iter().any(|v| pressed(*v)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn tap(vk: u16, extended: bool, times: usize, out: &mut Vec<INPUT>) {
    for _ in 0..times {
        out.push(key_input(vk, extended, false));
        out.push(key_input(vk, extended, true));
    }
}

/// Unicode keystrokes; a line break presses Enter (only used when pasting failed).
fn type_text(text: &str, out: &mut Vec<INPUT>) {
    for unit in text.encode_utf16() {
        if unit == u16::from(b'\n') {
            tap(VK_RETURN, false, 1, out);
            continue;
        }
        out.push(unicode_input(unit, false));
        out.push(unicode_input(unit, true));
    }
}

fn expand(erase: usize, trigger: String, parts: &[Part]) -> Done {
    wait_modifiers_released();
    let clipboard = if uses_clipboard(parts) {
        clip::text().unwrap_or_default()
    } else {
        String::new()
    };
    let (date, time) = (local::date(), local::time());
    let r = render(
        parts,
        &Values {
            date: &date,
            time: &time,
            clipboard: &clipboard,
        },
    );
    let mut inputs = Vec::new();
    tap(VK_BACK, false, erase, &mut inputs);
    let pasted = method(&r.text) == Method::Paste && paste(&r.text, r.back, inputs.clone());
    if !pasted {
        type_text(&r.text, &mut inputs);
        tap(VK_LEFT, true, r.back, &mut inputs);
        send(&inputs);
        release_held();
    }
    Done {
        trigger,
        inserted: caret_len(&r.text),
        back: r.back,
    }
}

/// Puts `text` on the clipboard, sends `inputs` + Ctrl+V and puts the old
/// clipboard back. False when the clipboard couldn't be used or its content
/// couldn't be kept (nothing was sent, so the caller types the text instead).
fn paste(text: &str, back: usize, mut inputs: Vec<INPUT>) -> bool {
    let Some(saved) = clip::save() else {
        return false;
    };
    let Some(seq) = clip::set_text(&text.replace('\n', "\r\n")) else {
        return false;
    };
    inputs.push(key_input(VK_CONTROL, false, false));
    inputs.push(key_input(VK_V, false, false));
    inputs.push(key_input(VK_V, false, true));
    inputs.push(key_input(VK_CONTROL, false, true));
    tap(VK_LEFT, true, back, &mut inputs);
    send(&inputs);
    release_held();
    // the app reads the clipboard while it handles Ctrl+V; give it time
    std::thread::sleep(Duration::from_millis(400));
    // something copied in the meantime wins over the old content
    if clip::sequence() == seq {
        clip::restore(&saved);
    }
    true
}

fn undo(d: &Done) {
    let mut inputs = Vec::new();
    tap(VK_RIGHT, true, d.back, &mut inputs);
    tap(VK_BACK, false, d.inserted, &mut inputs);
    type_text(&d.trigger, &mut inputs);
    send(&inputs);
    release_held();
}

// =====================================================================
//  Date and time in the user's regional format
// =====================================================================

mod local {
    use windows::Win32::Globalization::{DATE_SHORTDATE, GetDateFormatEx, GetTimeFormatEx, TIME_NOSECONDS};
    use windows::core::PCWSTR;

    fn text(buf: &[u16], n: i32) -> String {
        // n counts the final NUL
        let n = (n.max(1) - 1) as usize;
        String::from_utf16_lossy(&buf[..n.min(buf.len())])
    }

    /// Today in the short date format chosen in Windows' regional settings.
    pub fn date() -> String {
        let mut buf = [0u16; 128];
        let n = unsafe {
            GetDateFormatEx(
                PCWSTR::null(),
                DATE_SHORTDATE,
                None,
                PCWSTR::null(),
                Some(&mut buf),
                PCWSTR::null(),
            )
        };
        text(&buf, n)
    }

    /// Now in the short time format chosen in Windows' regional settings.
    pub fn time() -> String {
        let mut buf = [0u16; 128];
        let n = unsafe { GetTimeFormatEx(PCWSTR::null(), TIME_NOSECONDS, None, PCWSTR::null(), Some(&mut buf)) };
        text(&buf, n)
    }
}

// =====================================================================
//  Clipboard
// =====================================================================

mod clip {
    use std::time::Duration;

    use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardSequenceNumber,
        IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
    use windows::core::w;

    const CF_UNICODETEXT: u32 = 13;
    /// Larger items are not kept (they would be slow to copy around).
    const MAX_ITEM: usize = 32 << 20;

    pub type Saved = Vec<(u32, Vec<u8>)>;

    /// Opens the clipboard, retrying while another program holds it.
    struct Open;

    impl Open {
        fn new() -> Option<Self> {
            for _ in 0..20 {
                if unsafe { OpenClipboard(None) }.is_ok() {
                    return Some(Open);
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            None
        }
    }

    impl Drop for Open {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    pub fn sequence() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }

    /// Formats stored as memory blocks. GDI handles (bitmaps, metafiles,
    /// palettes) and private formats can't be copied this way; Windows
    /// recreates bitmaps from the DIB formats that are kept.
    fn copyable(f: u32) -> bool {
        !matches!(f, 2 | 3 | 9 | 14 | 0x80..=0x8F | 0x200..=0x3FF)
    }

    fn read(f: u32) -> Option<Vec<u8>> {
        unsafe {
            let h = GetClipboardData(f).ok()?;
            let g = HGLOBAL(h.0);
            let size = GlobalSize(g);
            if size == 0 || size > MAX_ITEM {
                return None;
            }
            let p = GlobalLock(g) as *const u8;
            if p.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(p, size).to_vec();
            let _ = GlobalUnlock(g);
            Some(bytes)
        }
    }

    fn write(f: u32, bytes: &[u8]) -> bool {
        unsafe {
            let Ok(g) = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) else {
                return false;
            };
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() {
                let _ = GlobalFree(Some(g));
                return false;
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            let _ = GlobalUnlock(g);
            // on success the clipboard owns the memory
            if SetClipboardData(f, Some(HANDLE(g.0))).is_err() {
                let _ = GlobalFree(Some(g));
                return false;
            }
            true
        }
    }

    /// The text on the clipboard, if any.
    pub fn text() -> Option<String> {
        let _open = Open::new()?;
        unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) }.ok()?;
        let bytes = read(CF_UNICODETEXT)?;
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .take_while(|u| *u != 0)
            .collect();
        Some(String::from_utf16_lossy(&units))
    }

    /// Everything on the clipboard, to put back later. None when the clipboard
    /// can't be opened, or it holds something that couldn't be kept.
    pub fn save() -> Option<Saved> {
        let _open = Open::new()?;
        let mut out = Vec::new();
        let mut lost = false;
        let mut f = 0;
        loop {
            f = unsafe { EnumClipboardFormats(f) };
            if f == 0 {
                break;
            }
            match copyable(f).then(|| read(f)).flatten() {
                Some(b) => out.push((f, b)),
                None => lost = true,
            }
        }
        // a bitmap also comes as a copyable DIB; with nothing kept, it would be lost
        (!out.is_empty() || !lost).then_some(out)
    }

    /// Replaces the clipboard with `text`, kept out of the clipboard history
    /// (Win+V) and cloud sync. Returns the new sequence number.
    pub fn set_text(text: &str) -> Option<u32> {
        let _open = Open::new()?;
        unsafe { EmptyClipboard() }.ok()?;
        let mut bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        bytes.extend([0, 0]);
        if !write(CF_UNICODETEXT, &bytes) {
            return None;
        }
        let zero = 0u32.to_le_bytes();
        unsafe {
            let exclude = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
            let history = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
            let cloud = RegisterClipboardFormatW(w!("CanUploadToCloudClipboard"));
            for f in [exclude, history, cloud] {
                if f != 0 {
                    write(f, &zero);
                }
            }
        }
        Some(sequence())
    }

    /// Puts back what `save` returned.
    pub fn restore(saved: &Saved) {
        let Some(_open) = Open::new() else { return };
        if unsafe { EmptyClipboard() }.is_err() {
            return;
        }
        for (f, b) in saved {
            write(*f, b);
        }
    }
}
