//! Shared app state: the config (saved on every change), recorder and player.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use tweakr_core::Config;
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
        }
    }

    pub fn save(&self, cfg: &Config) -> Result<(), String> {
        cfg.save(&self.path)
            .map_err(|e| format!("could not save settings: {e}"))
    }

    /// Changes the config with `f` and saves it.
    pub fn update<T>(&self, f: impl FnOnce(&mut Config) -> T) -> Result<T, String> {
        let mut cfg = self.config.lock().unwrap();
        let out = f(&mut cfg);
        self.save(&cfg)?;
        Ok(out)
    }
}
