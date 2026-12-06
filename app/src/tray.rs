//! Tray icon: shows the microphone state; click opens the window.
//! Its texts follow the language setting and change as soon as it does.

use std::sync::Mutex;
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

const ID: &str = "main";
const ICON: &[u8] = include_bytes!("../icons/tray.png");
const ICON_MUTED: &[u8] = include_bytes!("../icons/tray-muted.png");

struct TrayState {
    open_item: MenuItem<tauri::Wry>,
    mic_item: CheckMenuItem<tauri::Wry>,
    quit_item: MenuItem<tauri::Wry>,
    last: Mutex<Option<Option<bool>>>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let t = app.state::<AppState>().text();
    let open = MenuItem::with_id(app, "open", t.open_tweakr, true, None::<&str>)?;
    let mic = CheckMenuItem::with_id(app, "mic", t.mute_microphones, true, false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &mic, &PredefinedMenuItem::separator(app)?, &quit])?;

    TrayIconBuilder::with_id(ID)
        .icon(Image::from_bytes(ICON)?)
        .tooltip("Tweakr")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "open" => crate::show_main(app),
            "mic" => {
                let app = app.clone();
                std::thread::spawn(move || crate::hotkeys::mic_toggle(&app));
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                crate::show_main(tray.app_handle());
            }
        })
        .build(app)?;

    app.manage(TrayState {
        open_item: open,
        mic_item: mic,
        quit_item: quit,
        last: Mutex::new(None),
    });
    refresh(app);

    // the microphone can also be muted outside Tweakr: keep the icon honest
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(2));
            refresh(&app);
        }
    });
    Ok(())
}

// Tray changes run on the main thread, one after another, and read the language
// when they run: a language change can't be overwritten by an older text.

/// Shows the menu and tooltip in the language just chosen.
pub fn set_language(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(ts) = app2.try_state::<TrayState>() else {
            return;
        };
        let t = app2.state::<AppState>().text();
        let _ = ts.open_item.set_text(t.open_tweakr);
        let _ = ts.mic_item.set_text(t.mute_microphones);
        let _ = ts.quit_item.set_text(t.quit);
        *ts.last.lock().unwrap() = None; // forces the tooltip to be rewritten
    });
    refresh(app);
}

/// Updates icon, tooltip and menu check when the microphone state changed.
pub fn refresh(app: &AppHandle) {
    let state = tweakr_audio::mics_muted().ok().flatten();
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || apply(&app2, state));
}

fn apply(app: &AppHandle, state: Option<bool>) {
    let Some(ts) = app.try_state::<TrayState>() else { return };
    {
        let mut last = ts.last.lock().unwrap();
        if *last == Some(state) {
            return;
        }
        *last = Some(state);
    }
    let muted = state == Some(true);
    let t = app.state::<AppState>().text();
    let tip = match state {
        Some(true) => t.tray_mic_muted,
        Some(false) => t.tray_mic_live,
        None => t.tray_no_mic,
    };
    if let Some(tray) = app.tray_by_id(ID) {
        let _ = tray.set_icon(Image::from_bytes(if muted { ICON_MUTED } else { ICON }).ok());
        let _ = tray.set_tooltip(Some(tip));
    }
    let _ = ts.mic_item.set_checked(muted);
    let _ = ts.mic_item.set_enabled(state.is_some());
}
