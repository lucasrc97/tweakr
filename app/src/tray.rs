//! Tray icon: shows the microphone state; click opens the window.

use std::sync::Mutex;
use std::time::Duration;

use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const ID: &str = "main";
const ICON: &[u8] = include_bytes!("../icons/tray.png");
const ICON_MUTED: &[u8] = include_bytes!("../icons/tray-muted.png");

struct TrayState {
    mic_item: CheckMenuItem<tauri::Wry>,
    last: Mutex<Option<Option<bool>>>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Tweakr", true, None::<&str>)?;
    let mic = CheckMenuItem::with_id(app, "mic", "Mute microphones", true, false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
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
        mic_item: mic,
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

/// Updates icon, tooltip and menu check when the microphone state changed.
pub fn refresh(app: &AppHandle) {
    let state = tweakr_audio::mics_muted().ok().flatten();
    let Some(ts) = app.try_state::<TrayState>() else { return };
    {
        let mut last = ts.last.lock().unwrap();
        if *last == Some(state) {
            return;
        }
        *last = Some(state);
    }
    let muted = state == Some(true);
    let tip = match state {
        Some(true) => "Tweakr — microphone muted",
        Some(false) => "Tweakr — microphone live",
        None => "Tweakr — no microphone",
    };
    if let Some(tray) = app.tray_by_id(ID) {
        let _ = tray.set_icon(Image::from_bytes(if muted { ICON_MUTED } else { ICON }).ok());
        let _ = tray.set_tooltip(Some(tip));
    }
    let _ = ts.mic_item.set_checked(muted);
    let _ = ts.mic_item.set_enabled(state.is_some());
}
