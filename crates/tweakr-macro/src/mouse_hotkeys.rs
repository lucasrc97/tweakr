//! Mouse side buttons as global hotkeys ("Mouse4", "Ctrl+Mouse5").
//!
//! The global-shortcut plugin only knows keyboard keys, so these are caught
//! by a low-level mouse hook that runs while at least one mouse hotkey is set. A matched press is swallowed together with its release,
//! so the button's normal action (back/forward in a browser) doesn't run.

use tweakr_core::MouseButton;
use tweakr_core::hotkey::parts;

/// Names the UI writes for the side buttons.
pub const BACK: &str = "Mouse4";
pub const FORWARD: &str = "Mouse5";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouseHotkey {
    pub button: MouseButton,
    pub mods: Mods,
    pub owner: String,
}

/// True when the hotkey string uses a mouse button as its key.
pub fn is_mouse(keys: &str) -> bool {
    parts(keys).is_some_and(|(_, k)| button(&k).is_some())
}

fn button(key: &str) -> Option<MouseButton> {
    if key.eq_ignore_ascii_case(BACK) {
        Some(MouseButton::Back)
    } else if key.eq_ignore_ascii_case(FORWARD) {
        Some(MouseButton::Forward)
    } else {
        None
    }
}

impl MouseHotkey {
    /// Parses "Ctrl+Mouse4"; None for keyboard hotkeys.
    pub fn parse(keys: &str, owner: impl Into<String>) -> Option<Self> {
        let (mods, key) = parts(keys)?;
        let mut m = Mods::default();
        for x in mods {
            match x {
                "Ctrl" => m.ctrl = true,
                "Alt" => m.alt = true,
                "Shift" => m.shift = true,
                "Win" => m.win = true,
                _ => {}
            }
        }
        Some(Self {
            button: button(&key)?,
            mods: m,
            owner: owner.into(),
        })
    }
}

/// Owner of the hotkey for this button with exactly these modifiers.
pub fn find(list: &[MouseHotkey], button: MouseButton, mods: Mods) -> Option<&str> {
    list.iter()
        .find(|h| h.button == button && h.mods == mods)
        .map(|h| h.owner.as_str())
}

#[cfg(windows)]
pub(crate) use hook::is_hotkey;
#[cfg(windows)]
pub use hook::set;

#[cfg(windows)]
mod hook {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, OnceLock, mpsc};
    use std::thread::JoinHandle;

    use tweakr_core::MouseButton;
    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetMessageW, HC_ACTION, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW,
        PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_QUIT, WM_USER, WM_XBUTTONDOWN,
        WM_XBUTTONUP,
    };

    use super::{Mods, MouseHotkey, find};
    use crate::win::{cancel_lone_modifier, side_button};

    type Callback = Arc<dyn Fn(String) + Send + Sync>;

    static TABLE: Mutex<Vec<MouseHotkey>> = Mutex::new(Vec::new());
    static CALLBACK: OnceLock<Callback> = OnceLock::new();
    static THREAD: Mutex<Option<(u32, JoinHandle<()>)>> = Mutex::new(None);
    /// Back and forward presses that were swallowed, so their release is swallowed too.
    static SWALLOWED: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];

    /// Replaces the active mouse hotkeys and returns whether the mouse hook is
    /// running (always true for an empty list). `on_fire` gets the owner of a
    /// pressed hotkey; only the first callback passed is kept.
    ///
    /// The hook is installed again on every call: Windows silently removes a
    /// low-level hook that once answered too slowly, and this brings it back
    /// whenever hotkeys change.
    pub fn set(list: Vec<MouseHotkey>, on_fire: impl Fn(String) + Send + Sync + 'static) -> bool {
        let empty = list.is_empty();
        *TABLE.lock().unwrap() = list;
        let _ = CALLBACK.set(Arc::new(on_fire));

        let mut thread = THREAD.lock().unwrap();
        if let Some((tid, handle)) = thread.take() {
            // the thread created its queue before reporting, so the post can't be lost
            if unsafe { PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0)) }.is_ok() {
                let _ = handle.join();
            }
        }
        if empty {
            return true;
        }
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || unsafe {
            let hinst: Option<HINSTANCE> = GetModuleHandleW(None).ok().map(Into::into);
            let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(proc), hinst, 0);
            let mut msg = MSG::default();
            let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
            let _ = tx.send(hook.is_ok().then(|| GetCurrentThreadId()));
            if let Ok(h) = hook {
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
                let _ = UnhookWindowsHookEx(h);
            }
        });
        match rx.recv() {
            Ok(Some(tid)) => {
                *thread = Some((tid, handle));
                true
            }
            _ => {
                eprintln!("mouse hotkeys: could not install the mouse hook");
                false
            }
        }
    }

    /// True when this side button, with the modifiers held now, is an active
    /// hotkey. The recorder skips such presses: the hotkey runs instead.
    pub(crate) fn is_hotkey(button: MouseButton) -> bool {
        TABLE.try_lock().is_ok_and(|t| find(&t, button, mods()).is_some())
    }

    fn down(vk: i32) -> bool {
        unsafe { GetAsyncKeyState(vk) < 0 }
    }

    fn mods() -> Mods {
        Mods {
            ctrl: down(0x11),
            alt: down(0x12),
            shift: down(0x10),
            win: down(0x5B) || down(0x5C),
        }
    }

    unsafe extern "system" fn proc(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let msg = wp.0 as u32;
            if msg == WM_XBUTTONDOWN || msg == WM_XBUTTONUP {
                let m = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) };
                // Clicks sent by a macro never trigger hotkeys.
                if m.flags & LLMHF_INJECTED == 0
                    && let Some(b) = side_button(m.mouseData)
                {
                    let slot = &SWALLOWED[usize::from(b == MouseButton::Forward)];
                    if msg == WM_XBUTTONUP {
                        if slot.swap(false, Ordering::SeqCst) {
                            return LRESULT(1);
                        }
                    } else {
                        let held = mods();
                        // Never wait here: Windows drops slow hooks. If the table is
                        // being replaced right now, let this click through.
                        let owner = TABLE.try_lock().ok().and_then(|t| find(&t, b, held).map(str::to_owned));
                        if let (Some(owner), Some(cb)) = (owner, CALLBACK.get()) {
                            slot.store(true, Ordering::SeqCst);
                            let cb = cb.clone();
                            std::thread::spawn(move || {
                                if held.alt || held.win {
                                    // Alt or Win released alone would open the menu bar or Start.
                                    cancel_lone_modifier();
                                }
                                cb(owner)
                            });
                            return LRESULT(1);
                        }
                    }
                }
            }
        }
        unsafe { CallNextHookEx(None, code, wp, lp) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_side_buttons_with_and_without_modifiers() {
        let h = MouseHotkey::parse("Mouse4", "m1").unwrap();
        assert_eq!((h.button, h.mods), (MouseButton::Back, Mods::default()));
        let h = MouseHotkey::parse("shift+ctrl+mouse5", "m2").unwrap();
        assert_eq!(h.button, MouseButton::Forward);
        assert!(h.mods.ctrl && h.mods.shift && !h.mods.alt && !h.mods.win);
        assert!(MouseHotkey::parse("Ctrl+G", "x").is_none());
        assert!(is_mouse("Alt+Mouse4") && !is_mouse("Ctrl+M") && !is_mouse(""));
    }

    #[test]
    fn match_needs_the_exact_modifiers() {
        let list = vec![
            MouseHotkey::parse("Mouse4", "plain").unwrap(),
            MouseHotkey::parse("Ctrl+Mouse4", "ctrl").unwrap(),
        ];
        let ctrl = Mods {
            ctrl: true,
            ..Mods::default()
        };
        assert_eq!(find(&list, MouseButton::Back, Mods::default()), Some("plain"));
        assert_eq!(find(&list, MouseButton::Back, ctrl), Some("ctrl"));
        assert_eq!(find(&list, MouseButton::Forward, Mods::default()), None);
        assert_eq!(
            find(
                &list,
                MouseButton::Back,
                Mods {
                    alt: true,
                    ..Mods::default()
                }
            ),
            None
        );
    }
}
