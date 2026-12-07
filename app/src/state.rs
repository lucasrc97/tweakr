//! Shared app state: the config (saved on every change), recorder and player.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use tweakr_core::{Config, Messages, messages};
use tweakr_macro::{Player, Recorder};

pub struct AppState {
    pub config: Mutex<Config>,
    path: PathBuf,
    pub recorder: Mutex<Option<Recorder>>,
    pub player: Player,
    /// Registered shortcut id -> owner (built-in hotkey id or macro id).
    pub shortcuts: Mutex<HashMap<u32, String>>,
    /// True while the UI is recording a new hotkey.
    pub hotkeys_paused: AtomicBool,
    /// False when Windows refused the keyboard hook, so snippets can't expand.
    pub snippets_hook_ok: AtomicBool,
}

impl AppState {
    pub fn load(path: PathBuf) -> Self {
        Self {
            config: Mutex::new(Config::load(&path)),
            path,
            recorder: Mutex::new(None),
            player: Player::new(),
            shortcuts: Mutex::new(HashMap::new()),
            hotkeys_paused: AtomicBool::new(false),
            snippets_hook_ok: AtomicBool::new(true),
        }
    }

    pub fn save(&self, cfg: &Config) -> Result<(), String> {
        cfg.save(&self.path)
            .map_err(|e| (messages(cfg.settings.language).save_error)(&e.to_string()))
    }

    /// Backend texts in the current language. Locks the config: never call it while
    /// holding that lock.
    pub fn text(&self) -> &'static Messages {
        messages(self.config.lock().unwrap().settings.language)
    }

    /// Changes the config with `f` and saves it. When saving fails nothing changes,
    /// so memory never disagrees with the file (or with what the UI rolls back to).
    pub fn update<T>(&self, f: impl FnOnce(&mut Config) -> T) -> Result<T, String> {
        let mut cfg = self.config.lock().unwrap();
        let mut next = cfg.clone();
        let out = f(&mut next);
        self.save(&next)?;
        *cfg = next;
        Ok(out)
    }
}
