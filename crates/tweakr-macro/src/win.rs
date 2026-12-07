//! Windows side: low-level hooks for recording, SendInput for playback.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use tweakr_core::{Macro, MacroStep, MouseButton};
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MOUSE_EVENT_FLAGS,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, MapVirtualKeyW, SendInput,
    ToUnicodeEx, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, HC_ACTION, KBDLLHOOKSTRUCT,
    LLKHF_EXTENDED, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostQuitMessage,
    PostThreadMessageW, SetCursorPos, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SYSKEYDOWN, WM_USER, WM_XBUTTONDOWN, WM_XBUTTONUP, WindowFromPoint,
};

use crate::builder::{Builder, Outcome, Raw};
use crate::compose::{Composer, Translation};
use crate::keys;
use crate::plan::{Input, PlayError, plan};

// =====================================================================
//  Recording
// =====================================================================

pub enum RecEvent {
    /// The full step list after a change.
    Steps(Vec<MacroStep>),
    /// Esc was pressed; the recording thread is ending.
    Stopped,
}

type Callback = Box<dyn Fn(RecEvent) + Send>;

struct Ctx {
    builder: Builder,
    composer: Composer,
    start: Instant,
    cb: Callback,
    pid: u32,
    caps: bool,
}

thread_local! {
    // Hooks run on the thread that installed them, so the state lives there.
    static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
}

pub struct Recorder {
    thread: u32,
    handle: Option<JoinHandle<Vec<MacroStep>>>,
}

impl Recorder {
    /// Starts recording on a dedicated thread. `prefix` keeps step ids unique.
    pub fn start(prefix: String, cb: impl Fn(RecEvent) + Send + 'static) -> Result<Self> {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || unsafe {
            let caps = GetKeyState(0x14) & 1 == 1;
            CTX.with(|c| {
                *c.borrow_mut() = Some(Ctx {
                    builder: Builder::new(prefix),
                    composer: Composer::default(),
                    start: Instant::now(),
                    cb: Box::new(cb),
                    pid: GetCurrentProcessId(),
                    caps,
                })
            });
            let hinst: Option<HINSTANCE> = GetModuleHandleW(None).ok().map(Into::into);
            let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(kb_proc), hinst, 0);
            let ms = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hinst, 0);
            // make sure the thread has a message queue before anyone posts WM_QUIT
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
            CTX.with(|c| c.borrow_mut().take())
                .map(|c| c.builder.steps)
                .unwrap_or_default()
        });
        match rx.recv()? {
            Some(thread) => Ok(Self {
                thread,
                handle: Some(handle),
            }),
            None => {
                let _ = handle.join();
                bail!("could not install the keyboard and mouse hooks")
            }
        }
    }

    /// Stops (if still running) and returns the recorded steps.
    pub fn stop(mut self) -> Vec<MacroStep> {
        unsafe {
            let _ = PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0));
        }
        self.handle.take().and_then(|h| h.join().ok()).unwrap_or_default()
    }
}

pub(crate) fn pid_of(hwnd: windows::Win32::Foundation::HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

pub(crate) fn pressed(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) < 0 }
}

/// Text a key press produces in the foreground window's layout,
/// without touching the keyboard state (flag 0x4), so dead keys keep working.
pub(crate) unsafe fn translate(vk: u32, scan: u32, caps: bool) -> Translation {
    let mut state = [0u8; 256];
    for v in [0x10u16, 0x11, 0x12, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5] {
        if pressed(v) {
            state[v as usize] = 0x80;
        }
    }
    if caps {
        state[0x14] = 0x01;
    }
    let mut buf = [0u16; 8];
    unsafe {
        let layout = GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None));
        let n = ToUnicodeEx(vk, scan, &state, &mut buf, 0x4, Some(layout));
        match n {
            n if n < 0 => char::from_u32(buf[0] as u32).map_or(Translation::None, Translation::Dead),
            0 => Translation::None,
            n => Translation::Text(String::from_utf16_lossy(&buf[..n as usize])),
        }
    }
}

fn emit(ctx: &Ctx, out: Outcome) -> bool {
    match out {
        Outcome::Changed => (ctx.cb)(RecEvent::Steps(ctx.builder.steps.clone())),
        Outcome::Stop => {
            (ctx.cb)(RecEvent::Stopped);
            unsafe { PostQuitMessage(0) };
            return true; // swallow the Esc
        }
        Outcome::Same => {}
    }
    false
}

unsafe extern "system" fn kb_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        if k.flags.0 & LLKHF_INJECTED.0 == 0 {
            let swallow = CTX.with(|c| c.borrow_mut().as_mut().is_some_and(|ctx| on_key(ctx, k, wp.0 as u32)));
            if swallow {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

fn on_key(ctx: &mut Ctx, k: &KBDLLHOOKSTRUCT, msg: u32) -> bool {
    let t = ctx.start.elapsed().as_millis() as u64;
    let vk = k.vkCode as u16;
    let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    if !down {
        ctx.builder.push(Raw::KeyUp { vk }, t);
        return false;
    }
    if vk == 0x14 {
        ctx.caps = !ctx.caps;
    }
    // Keys typed into Tweakr itself are not recorded (but Esc still stops).
    let own = pid_of(unsafe { GetForegroundWindow() }) == ctx.pid;
    if own && vk != 0x1B {
        return false;
    }
    let mut text = None;
    if !keys::is_modifier(vk) {
        let tr = unsafe { translate(k.vkCode, k.scanCode, ctx.caps) };
        let dead = matches!(tr, Translation::Dead(_));
        text = ctx.composer.feed(tr);
        if dead && text.is_none() {
            return false; // wait for the next key to know the accented letter
        }
    }
    let extended = k.flags.0 & LLKHF_EXTENDED.0 != 0;
    let out = ctx.builder.push(Raw::KeyDown { vk, extended, text }, t);
    emit(ctx, out)
}

unsafe extern "system" fn mouse_proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let msg = wp.0 as u32;
        let m = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) };
        let ev = match msg {
            WM_LBUTTONDOWN | WM_LBUTTONUP => Some((MouseButton::Left, msg == WM_LBUTTONDOWN)),
            WM_RBUTTONDOWN | WM_RBUTTONUP => Some((MouseButton::Right, msg == WM_RBUTTONDOWN)),
            WM_MBUTTONDOWN | WM_MBUTTONUP => Some((MouseButton::Middle, msg == WM_MBUTTONDOWN)),
            // A side button that is a hotkey runs its hotkey and is not recorded.
            WM_XBUTTONDOWN | WM_XBUTTONUP => side_button(m.mouseData)
                .filter(|b| !crate::mouse_hotkeys::is_hotkey(*b))
                .map(|b| (b, msg == WM_XBUTTONDOWN)),
            _ => None,
        };
        if (ev.is_some() || msg == WM_MOUSEWHEEL) && m.flags & LLMHF_INJECTED == 0 {
            CTX.with(|c| {
                if let Some(ctx) = c.borrow_mut().as_mut() {
                    on_mouse(ctx, m, ev);
                }
            });
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// Side button in the high word of `mouseData` (XBUTTON1 = back, XBUTTON2 = forward).
pub(crate) fn side_button(mouse_data: u32) -> Option<MouseButton> {
    match (mouse_data >> 16) as u16 {
        1 => Some(MouseButton::Back),
        2 => Some(MouseButton::Forward),
        _ => None,
    }
}

fn on_mouse(ctx: &mut Ctx, m: &MSLLHOOKSTRUCT, ev: Option<(MouseButton, bool)>) {
    // Clicks on Tweakr's own window (e.g. the Stop button) are not recorded.
    if pid_of(unsafe { WindowFromPoint(m.pt) }) == ctx.pid {
        return;
    }
    let t = ctx.start.elapsed().as_millis() as u64;
    let raw = match ev {
        Some((button, down)) => Raw::Button {
            button,
            down,
            x: m.pt.x,
            y: m.pt.y,
        },
        None => Raw::Wheel {
            notches: ((m.mouseData >> 16) as i16 as i32) / 120,
        },
    };
    let out = ctx.builder.push(raw, t);
    emit(ctx, out);
}

// =====================================================================
//  Playback
// =====================================================================

#[derive(Clone, Default)]
pub struct Player {
    stop: Arc<AtomicBool>,
    current: Arc<Mutex<Option<String>>>,
}

impl Player {
    pub fn new() -> Self {
        Self::default()
    }

    /// Id of the macro running now.
    pub fn playing(&self) -> Option<String> {
        self.current.lock().unwrap().clone()
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Runs the macro on a background thread after `start_delay_ms`.
    /// `on_done` gets None when it finished, Some(error) otherwise.
    pub fn play(
        &self,
        m: &Macro,
        start_delay_ms: u32,
        on_done: impl FnOnce(Option<String>) + Send + 'static,
    ) -> std::result::Result<(), PlayError> {
        let inputs = plan(m).map_err(PlayError::Plan)?;
        {
            let mut cur = self.current.lock().unwrap();
            if cur.is_some() {
                return Err(PlayError::Busy);
            }
            *cur = Some(m.id.clone());
        }
        self.stop.store(false, Ordering::SeqCst);
        let (stop, current, repeat) = (self.stop.clone(), self.current.clone(), m.repeat);
        std::thread::spawn(move || {
            let mut sender = Sender {
                stop: &stop,
                down: HashSet::new(),
            };
            if sender.sleep(start_delay_ms) {
                wait_modifiers_released(&stop);
                let mut run = 0u32;
                while !stop.load(Ordering::SeqCst) && (repeat == 0 || run < repeat) {
                    for i in &inputs {
                        if !sender.send(i) {
                            break;
                        }
                    }
                    run += 1;
                    if repeat == 0 && !sender.sleep(10) {
                        break; // endless loop: never spin without a pause
                    }
                }
            }
            sender.release_all();
            *current.lock().unwrap() = None;
            on_done(None);
        });
        Ok(())
    }
}

/// The hotkey that started a macro is usually still held (e.g. Ctrl+Shift);
/// wait up to 1.5 s for it to be released so it does not mix with the macro.
fn wait_modifiers_released(stop: &AtomicBool) {
    let until = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < until && !stop.load(Ordering::SeqCst) {
        if ![0x10u16, 0x11, 0x12, 0x5B, 0x5C].iter().any(|v| pressed(*v)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

struct Sender<'a> {
    stop: &'a AtomicBool,
    /// Keys pressed by the macro and not released yet.
    down: HashSet<(u16, bool)>,
}

impl Sender<'_> {
    /// Sleeps in small slices; false when stopped.
    fn sleep(&self, ms: u32) -> bool {
        let until = Instant::now() + Duration::from_millis(ms as u64);
        while Instant::now() < until {
            if self.stop.load(Ordering::SeqCst) {
                return false;
            }
            let left = until
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(10));
            std::thread::sleep(left);
        }
        !self.stop.load(Ordering::SeqCst)
    }

    fn send(&mut self, i: &Input) -> bool {
        if self.stop.load(Ordering::SeqCst) {
            return false;
        }
        match *i {
            Input::SleepMs(ms) => return self.sleep(ms),
            Input::Key { vk, extended, up } => {
                if up {
                    self.down.remove(&(vk, extended));
                } else {
                    self.down.insert((vk, extended));
                }
                send(&[key_input(vk, extended, up)]);
            }
            Input::Unicode(u) => {
                send(&[unicode_input(u, false), unicode_input(u, true)]);
                std::thread::sleep(Duration::from_millis(1));
            }
            Input::MoveTo { x, y } => unsafe {
                let _ = SetCursorPos(x, y);
            },
            Input::Button { button, up } => {
                let f = match (button, up) {
                    (MouseButton::Left, false) => MOUSEEVENTF_LEFTDOWN,
                    (MouseButton::Left, true) => MOUSEEVENTF_LEFTUP,
                    (MouseButton::Right, false) => MOUSEEVENTF_RIGHTDOWN,
                    (MouseButton::Right, true) => MOUSEEVENTF_RIGHTUP,
                    (MouseButton::Middle, false) => MOUSEEVENTF_MIDDLEDOWN,
                    (MouseButton::Middle, true) => MOUSEEVENTF_MIDDLEUP,
                    (MouseButton::Back | MouseButton::Forward, false) => MOUSEEVENTF_XDOWN,
                    (MouseButton::Back | MouseButton::Forward, true) => MOUSEEVENTF_XUP,
                };
                let data = match button {
                    MouseButton::Back => 1,    // XBUTTON1
                    MouseButton::Forward => 2, // XBUTTON2
                    _ => 0,
                };
                send(&[mouse_input(f, data)]);
            }
            Input::Wheel(delta) => send(&[mouse_input(MOUSEEVENTF_WHEEL, delta)]),
        }
        true
    }

    /// Never leave a key held down when a macro is stopped mid-combo.
    fn release_all(&mut self) {
        for (vk, ext) in self.down.drain() {
            send(&[key_input(vk, ext, true)]);
        }
    }
}

pub(crate) fn send(inputs: &[INPUT]) {
    unsafe {
        SendInput(inputs, size_of::<INPUT>() as i32);
    }
}

/// Taps an unassigned key (VK 0xFF) so that releasing a lone Alt or Win key
/// does nothing; used after a mouse hotkey swallowed the click in between.
pub(crate) fn cancel_lone_modifier() {
    send(&[key_input(0xFF, false, false), key_input(0xFF, false, true)]);
}

pub(crate) fn key_input(vk: u16, extended: bool, up: bool) -> INPUT {
    let mut flags = Default::default();
    if extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

pub(crate) fn unicode_input(unit: u16, up: bool) -> INPUT {
    let mut flags = KEYEVENTF_UNICODE;
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn mouse_input(flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: data as u32,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}
