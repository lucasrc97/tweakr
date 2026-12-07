//! Tweakr — Tauri app: window, tray, global hotkeys, snippets and the commands the UI calls.

mod commands;
mod feedback;
mod hotkeys;
mod state;
mod tray;

use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use crate::state::AppState;

pub const MAIN: &str = "main";

pub fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // must be first: a second launch just brings the running window forward
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main(app)))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(hotkeys::plugin())
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let state = AppState::load(dir.join("config.json"));
            let settings = state.config.lock().unwrap().settings.clone();
            app.manage(state);

            // keep the Windows "Run" entry in sync with the setting
            let auto = app.autolaunch();
            if auto.is_enabled().unwrap_or(false) != settings.start_with_windows {
                let _ = if settings.start_with_windows {
                    auto.enable()
                } else {
                    auto.disable()
                };
            }

            tray::create(app.handle())?;
            feedback::create_osd(app.handle())?;
            hotkeys::register_all(app.handle());
            commands::apply_snippets(app.handle());
            commands::apply_theme(app.handle(), settings.theme);

            if !std::env::args().any(|a| a == "--minimized") {
                show_main(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let to_tray = app.state::<AppState>().config.lock().unwrap().settings.close_to_tray;
                if to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    app.exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_settings,
            commands::set_hotkey,
            commands::pause_hotkeys,
            commands::audio_snapshot,
            commands::set_output,
            commands::set_app,
            commands::set_mic,
            commands::toggle_mics,
            commands::set_checked_app,
            commands::set_hotkey_target,
            commands::save_macro,
            commands::delete_macro,
            commands::start_recording,
            commands::stop_recording,
            commands::play_macro,
            commands::stop_macro,
            commands::save_snippet,
            commands::delete_snippet,
            commands::set_snippets_enabled,
            commands::set_excluded_apps,
            commands::snippets_hook_ok,
        ])
        .run(tauri::generate_context!())
        .expect("error while starting Tweakr");
}
