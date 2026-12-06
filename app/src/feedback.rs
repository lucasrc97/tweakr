//! Feedback after a hotkey: a short beep and an on-screen notice.
//! The notice window never takes focus and lets clicks pass through,
//! so it is safe to show over games and fullscreen apps.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use crate::state::AppState;

const OSD: &str = "osd";
const OSD_W: f64 = 300.0;
const OSD_H: f64 = 56.0;
static OSD_GEN: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Serialize)]
struct Notice<'a> {
    text: &'a str,
    /// "muted" | "live" | "info"
    tone: &'a str,
    /// Language of `text`, for the notice page's `lang`.
    lang: &'a str,
}

pub fn create_osd(app: &AppHandle) -> tauri::Result<()> {
    let title = app.state::<AppState>().text().notice_title;
    let w = WebviewWindowBuilder::new(app, OSD, WebviewUrl::App("osd.html".into()))
        .title(title)
        .inner_size(OSD_W, OSD_H)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .visible(false)
        .build()?;
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe {
            let h = HWND(hwnd.0);
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let add = (WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_LAYERED).0 as isize;
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex | add);
        }
    }
    let _ = w;
    Ok(())
}

/// Retitles the notice window after a language change.
pub fn set_language(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(OSD) {
        let _ = w.set_title(app.state::<AppState>().text().notice_title);
    }
}

fn settings(app: &AppHandle) -> (bool, bool, &'static str) {
    let s = app.state::<AppState>();
    let c = s.config.lock().unwrap();
    (c.settings.beep, c.settings.osd, c.settings.language.code())
}

/// Mute/unmute feedback: low beep = muted, high beep = live.
pub fn notify(app: &AppHandle, text: &str, muted: bool) {
    let (beep, osd, lang) = settings(app);
    if beep {
        std::thread::spawn(move || play_beep(if muted { 400 } else { 1000 }));
    }
    if osd {
        show(app, text, if muted { "muted" } else { "live" }, lang);
    }
}

/// Neutral notice (nothing found, errors, macro started…).
pub fn notice(app: &AppHandle, text: &str) {
    let (_, osd, lang) = settings(app);
    if osd {
        show(app, text, "info", lang);
    }
}

fn play_beep(freq: u32) {
    #[cfg(windows)]
    unsafe {
        let _ = windows::Win32::System::Diagnostics::Debug::Beep(freq, 120);
    }
    #[cfg(not(windows))]
    let _ = freq;
}

fn show(app: &AppHandle, text: &str, tone: &str, lang: &str) {
    let Some(w) = app.get_webview_window(OSD) else { return };
    let _ = app.emit_to(OSD, "osd", Notice { text, tone, lang });

    // bottom center of the monitor with the cursor (fallback: primary)
    let mon = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = mon {
        let scale = m.scale_factor();
        let _ = w.set_size(LogicalSize::new(OSD_W, OSD_H));
        let (mw, mh) = (m.size().width as f64, m.size().height as f64);
        let (pos_x, pos_y) = (m.position().x as f64, m.position().y as f64);
        let x = pos_x + (mw - OSD_W * scale) / 2.0;
        let y = pos_y + mh - (OSD_H + 96.0) * scale;
        let _ = w.set_position(PhysicalPosition::new(x as i32, y as i32));
    }
    show_no_activate(&w);

    let generation = OSD_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let w2 = w.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1400));
        if OSD_GEN.load(Ordering::SeqCst) == generation {
            let _ = w2.hide();
        }
    });
}

fn show_no_activate(w: &tauri::WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::*;
        unsafe {
            let h = HWND(hwnd.0);
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let _ = SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        return;
    }
    let _ = w.show();
}
