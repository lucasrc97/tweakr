//! Commands called by the UI. Errors are plain strings shown in a toast.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use tweakr_audio::AudioSnapshot;
use tweakr_core::{Config, HotkeyTarget, Macro, MacroStep, Settings, Theme, messages};
use tweakr_macro::plan::{PlayError, StepError};
use tweakr_macro::{RecEvent, Recorder};

use crate::state::AppState;
use crate::{feedback, hotkeys, tray};

type Res<T> = Result<T, String>;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ---------- config & settings ----------

#[tauri::command]
pub fn get_config(state: State<AppState>) -> Config {
    state.config.lock().unwrap().clone()
}

pub fn apply_theme(app: &AppHandle, theme: Theme) {
    let t = match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    };
    if let Some(w) = app.get_webview_window(crate::MAIN) {
        let _ = w.set_theme(t);
    }
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> Res<()> {
    let auto = app.autolaunch();
    if auto.is_enabled().unwrap_or(false) != settings.start_with_windows {
        let r = if settings.start_with_windows {
            auto.enable()
        } else {
            auto.disable()
        };
        r.map_err(|e| (messages(settings.language).startup_error)(&e.to_string()))?;
    }
    apply_theme(&app, settings.theme);
    let language_changed = state.update(|c| {
        let changed = c.settings.language != settings.language;
        c.settings = settings;
        changed
    })?;
    if language_changed {
        tray::set_language(&app);
        feedback::set_language(&app);
    }
    Ok(())
}

// ---------- hotkeys ----------

fn owner_label(cfg: &Config, owner: &str) -> String {
    use tweakr_core::config::{HK_APP_MUTE, HK_MIC_MUTE, HK_OPEN};
    let t = messages(cfg.settings.language);
    match owner {
        HK_OPEN => (t.hotkey_label)(t.open_tweakr),
        HK_MIC_MUTE => (t.hotkey_label)(t.hotkey_mute_mic),
        HK_APP_MUTE => (t.hotkey_label)(t.hotkey_mute_apps),
        id => cfg
            .macros
            .iter()
            .find(|m| m.id == id)
            .map_or_else(|| id.to_string(), |m| (t.macro_label)(&m.name)),
    }
}

/// Checks a hotkey before it is saved for `owner`.
fn check_hotkey(cfg: &Config, owner: &str, keys: &str) -> Res<()> {
    if keys.is_empty() {
        return Ok(());
    }
    let t = messages(cfg.settings.language);
    hotkeys::validate(keys, t)?;
    if let Some(other) = cfg.hotkey_owner(keys, owner) {
        return Err((t.hotkey_in_use)(keys, &owner_label(cfg, &other)));
    }
    Ok(())
}

/// Re-registers all hotkeys; if `owner`'s failed, restores `undo` and reports it.
fn reregister(app: &AppHandle, state: &AppState, owner: &str, undo: impl FnOnce(&mut Config)) -> Res<()> {
    let failed = hotkeys::register_all(app);
    if failed.iter().any(|f| f == owner) {
        let mouse = state
            .config
            .lock()
            .unwrap()
            .active_hotkeys()
            .iter()
            .any(|(o, k)| o == owner && tweakr_macro::mouse_hotkeys::is_mouse(k));
        state.update(undo)?;
        hotkeys::register_all(app);
        let t = state.text();
        return Err(if mouse { t.mouse_hook_refused } else { t.hotkey_taken }.into());
    }
    Ok(())
}

#[tauri::command]
pub fn set_hotkey(app: AppHandle, state: State<AppState>, id: String, keys: String) -> Res<()> {
    let old = {
        let cfg = state.config.lock().unwrap();
        if !cfg.hotkeys.contains_key(&id) {
            return Err((messages(cfg.settings.language).unknown_hotkey)(&id));
        }
        check_hotkey(&cfg, &id, &keys)?;
        cfg.hotkeys[&id].clone()
    };
    state.update(|c| c.hotkeys.insert(id.clone(), keys))?;
    reregister(&app, &state, &id, |c| {
        c.hotkeys.insert(id.clone(), old);
    })
}

/// Pauses global hotkeys while the UI records a new one,
/// so pressing the current combination doesn't trigger it.
#[tauri::command]
pub fn pause_hotkeys(app: AppHandle, state: State<AppState>, paused: bool) {
    state.hotkeys_paused.store(paused, Ordering::SeqCst);
    hotkeys::register_all(&app);
}

// ---------- audio ----------

#[tauri::command(async)]
pub fn audio_snapshot() -> Res<AudioSnapshot> {
    tweakr_audio::snapshot().map_err(err)
}

#[tauri::command(async)]
pub fn set_output(volume: Option<u8>, mute: Option<bool>) -> Res<()> {
    tweakr_audio::set_output(volume, mute).map_err(err)
}

#[tauri::command(async)]
pub fn set_app(id: String, volume: Option<u8>, mute: Option<bool>) -> Res<()> {
    tweakr_audio::set_app(&id, volume, mute).map_err(err)
}

#[tauri::command(async)]
pub fn set_mic(app: AppHandle, id: String, volume: Option<u8>, mute: Option<bool>) -> Res<()> {
    tweakr_audio::set_mic(&id, volume, mute).map_err(err)?;
    tray::refresh(&app);
    Ok(())
}

/// Same as the hotkey: returns the new state (None = no microphone).
#[tauri::command(async)]
pub fn toggle_mics(app: AppHandle) -> Res<Option<bool>> {
    let r = tweakr_audio::toggle_mics().map_err(err)?;
    tray::refresh(&app);
    Ok(r)
}

#[tauri::command]
pub fn set_checked_app(state: State<AppState>, id: String, checked: bool) -> Res<()> {
    state.update(|c| {
        if checked {
            c.audio.checked_apps.insert(id);
        } else {
            c.audio.checked_apps.remove(&id);
        }
    })
}

#[tauri::command]
pub fn set_hotkey_target(state: State<AppState>, target: HotkeyTarget) -> Res<()> {
    state.update(|c| c.audio.hotkey_target = target)
}

// ---------- macros ----------

#[tauri::command]
pub fn save_macro(app: AppHandle, state: State<AppState>, mac: Macro) -> Res<()> {
    let old = {
        let cfg = state.config.lock().unwrap();
        check_hotkey(&cfg, &mac.id, &mac.hotkey)?;
        cfg.macros.iter().find(|m| m.id == mac.id).cloned()
    };
    let hotkey_changed = old
        .as_ref()
        .is_none_or(|o| o.hotkey != mac.hotkey || o.enabled != mac.enabled);
    let id = mac.id.clone();
    state.update(|c| match c.macros.iter_mut().find(|m| m.id == mac.id) {
        Some(m) => *m = mac,
        None => c.macros.insert(0, mac),
    })?;
    if hotkey_changed {
        reregister(&app, &state, &id, |c| {
            if let (Some(m), Some(o)) = (c.macros.iter_mut().find(|m| m.id == id), old) {
                m.hotkey = o.hotkey;
                m.enabled = o.enabled;
            }
        })?;
    }
    Ok(())
}

#[tauri::command]
pub fn delete_macro(app: AppHandle, state: State<AppState>, id: String) -> Res<()> {
    if state.player.playing().as_deref() == Some(id.as_str()) {
        state.player.stop();
    }
    state.update(|c| c.macros.retain(|m| m.id != id))?;
    hotkeys::register_all(&app);
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordingSteps {
    macro_id: String,
    steps: Vec<MacroStep>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MacroId {
    macro_id: Option<String>,
}

#[tauri::command]
pub fn start_recording(app: AppHandle, state: State<AppState>, macro_id: String) -> Res<()> {
    let mut rec = state.recorder.lock().unwrap();
    if rec.is_some() {
        return Err(state.text().already_recording.into());
    }
    if state.player.playing().is_some() {
        return Err(state.text().stop_macro_first.into());
    }
    let prefix = format!(
        "r{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
    );
    let id = macro_id.clone();
    *rec = Some(
        Recorder::start(prefix, move |ev| match ev {
            RecEvent::Steps(steps) => {
                let _ = app.emit(
                    "macro-recording",
                    RecordingSteps {
                        macro_id: id.clone(),
                        steps,
                    },
                );
            }
            RecEvent::Stopped => {
                let _ = app.emit(
                    "macro-recording-stopped",
                    MacroId {
                        macro_id: Some(id.clone()),
                    },
                );
            }
        })
        .map_err(err)?,
    );
    Ok(())
}

/// Ends the recording (also after Esc) and returns the recorded steps.
#[tauri::command(async)]
pub fn stop_recording(state: State<'_, AppState>) -> Vec<MacroStep> {
    let rec = state.recorder.lock().unwrap().take();
    rec.map(Recorder::stop).unwrap_or_default()
}

fn start_macro(app: &AppHandle, m: &Macro, delay_ms: u32) -> Res<()> {
    let state = app.state::<AppState>();
    let t = state.text();
    if state.recorder.lock().unwrap().is_some() {
        return Err(t.cant_play_while_recording.into());
    }
    if m.steps.is_empty() {
        return Err(t.macro_no_steps.into());
    }
    let app2 = app.clone();
    state
        .player
        .play(m, delay_ms, move |_| {
            let _ = app2.emit("macro-playing", MacroId { macro_id: None });
        })
        .map_err(|e| match e {
            PlayError::Busy => t.another_macro_running.to_string(),
            PlayError::Plan(p) => match p.error {
                StepError::NoKeys => (t.step_no_keys)(p.step),
                StepError::UnknownKey(k) => (t.step_unknown_key)(p.step, &k),
            },
        })?;
    let _ = app.emit(
        "macro-playing",
        MacroId {
            macro_id: Some(m.id.clone()),
        },
    );
    Ok(())
}

/// Hotkey of a macro: starts it, or stops it when it is already running.
pub fn toggle_macro(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    if state.player.playing().as_deref() == Some(id) {
        state.player.stop();
        feedback::notice(app, state.text().macro_stopped);
        return;
    }
    let m = state.config.lock().unwrap().macros.iter().find(|m| m.id == id).cloned();
    let Some(m) = m else { return };
    if let Err(e) = start_macro(app, &m, 0) {
        feedback::notice(app, &e);
    }
}

#[tauri::command]
pub fn play_macro(app: AppHandle, state: State<AppState>, id: String, delay_ms: u32) -> Res<()> {
    let m = state.config.lock().unwrap().macros.iter().find(|m| m.id == id).cloned();
    start_macro(&app, &m.ok_or(state.text().macro_not_found)?, delay_ms)
}

#[tauri::command]
pub fn stop_macro(state: State<AppState>) {
    state.player.stop();
}
