//! Global hotkeys: built-in actions and macro shortcuts.

use std::sync::atomic::Ordering;

use tauri::{AppHandle, Emitter, Manager, Wry, plugin::TauriPlugin};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tweakr_core::config::{HK_APP_MUTE, HK_MIC_MUTE, HK_OPEN};
use tweakr_core::{HotkeyTarget, hotkey};

use crate::state::AppState;
use crate::{feedback, tray};

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let state = app.state::<AppState>();
            let owner = state.shortcuts.lock().unwrap().get(&shortcut.id()).cloned();
            if let Some(owner) = owner {
                let app = app.clone();
                // never block the event loop with audio or input work
                std::thread::spawn(move || dispatch(&app, &owner));
            }
        })
        .build()
}

/// Parses a UI hotkey string into a shortcut, or explains why it can't be used.
pub fn parse(keys: &str) -> Result<Shortcut, String> {
    hotkey::to_accelerator(keys)
        .and_then(|a| a.parse::<Shortcut>().ok())
        .ok_or_else(|| format!("\"{keys}\" can't be used as a hotkey"))
}

/// Unregisters everything and registers the current hotkeys again
/// (unless paused). Returns the owners that failed to register.
pub fn register_all(app: &AppHandle) -> Vec<String> {
    let gs = app.global_shortcut();
    let state = app.state::<AppState>();
    let _ = gs.unregister_all();
    let mut map = state.shortcuts.lock().unwrap();
    map.clear();
    if state.hotkeys_paused.load(Ordering::SeqCst) {
        return vec![];
    }
    let mut failed = Vec::new();
    for (owner, keys) in state.config.lock().unwrap().active_hotkeys() {
        match parse(&keys).and_then(|s| gs.register(s).map(|_| s).map_err(|e| e.to_string())) {
            Ok(s) => {
                map.insert(s.id(), owner);
            }
            Err(e) => {
                eprintln!("hotkey {owner} ({keys}): {e}");
                failed.push(owner);
            }
        }
    }
    failed
}

pub fn dispatch(app: &AppHandle, owner: &str) {
    match owner {
        HK_OPEN => {
            let app2 = app.clone();
            let _ = app.run_on_main_thread(move || crate::show_main(&app2));
        }
        HK_MIC_MUTE => mic_toggle(app),
        HK_APP_MUTE => {
            let (target, checked) = {
                let s = app.state::<AppState>();
                let c = s.config.lock().unwrap();
                (c.audio.hotkey_target, c.audio.checked_apps.clone())
            };
            let res = tweakr_audio::toggle_apps(|exe| target == HotkeyTarget::All || checked.contains(exe));
            match res {
                Ok(Some(m)) => feedback::notify(app, if m { "Apps muted" } else { "Apps unmuted" }, m),
                Ok(None) => feedback::notice(app, "No checked app is playing sound"),
                Err(e) => feedback::notice(app, &format!("Audio error: {e}")),
            }
            let _ = app.emit("audio-changed", ());
        }
        macro_id => crate::commands::toggle_macro(app, macro_id),
    }
}

pub fn mic_toggle(app: &AppHandle) {
    match tweakr_audio::toggle_mics() {
        Ok(Some(m)) => feedback::notify(app, if m { "Microphone muted" } else { "Microphone live" }, m),
        Ok(None) => feedback::notice(app, "No microphone found"),
        Err(e) => feedback::notice(app, &format!("Audio error: {e}")),
    }
    tray::refresh(app);
    let _ = app.emit("audio-changed", ());
}
