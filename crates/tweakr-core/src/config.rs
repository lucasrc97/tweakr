//! Configuration saved as JSON in the user's app data folder.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::language::Language;
use crate::macros::Macro;
use crate::snippets::SnippetsConfig;

pub const HK_OPEN: &str = "general.open";
pub const HK_MIC_MUTE: &str = "audio.micMute";
pub const HK_APP_MUTE: &str = "audio.appMute";

/// Built-in hotkeys and their default keys.
pub const DEFAULT_HOTKEYS: [(&str, &str); 3] = [
    (HK_OPEN, "Ctrl+Alt+G"),
    (HK_MIC_MUTE, "Ctrl+Alt+H"),
    (HK_APP_MUTE, "Ctrl+Alt+N"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: Theme,
    pub language: Language,
    pub start_with_windows: bool,
    pub close_to_tray: bool,
    pub beep: bool,
    pub osd: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            language: Language::En,
            start_with_windows: false,
            close_to_tray: true,
            beep: true,
            osd: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum HotkeyTarget {
    #[default]
    Checked,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioConfig {
    /// Executables (lowercase, e.g. "spotify.exe") muted by the sound hotkey.
    pub checked_apps: BTreeSet<String>,
    pub hotkey_target: HotkeyTarget,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub settings: Settings,
    /// Hotkey id -> keys ("" = no hotkey).
    pub hotkeys: BTreeMap<String, String>,
    pub audio: AudioConfig,
    pub macros: Vec<Macro>,
    pub snippets: SnippetsConfig,
}

impl Default for Config {
    fn default() -> Self {
        let mut c = Self {
            settings: Settings::default(),
            hotkeys: BTreeMap::new(),
            audio: AudioConfig::default(),
            macros: Vec::new(),
            snippets: SnippetsConfig::default(),
        };
        c.fill_defaults();
        c
    }
}

impl Config {
    /// Adds built-in hotkeys missing from the map. A hotkey the user
    /// cleared is kept as "" and is not restored.
    pub fn fill_defaults(&mut self) {
        for (id, keys) in DEFAULT_HOTKEYS {
            self.hotkeys.entry(id.to_string()).or_insert_with(|| keys.to_string());
        }
    }

    /// Reads the file; a missing or broken file gives the defaults.
    pub fn load(path: &Path) -> Self {
        let mut c: Config = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        c.fill_defaults();
        c
    }

    /// Writes to a temporary file first, so a crash never leaves a half-written config.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }

    /// Who else uses `keys`: a built-in hotkey id or a macro id.
    pub fn hotkey_owner(&self, keys: &str, except: &str) -> Option<String> {
        if keys.is_empty() {
            return None;
        }
        let same = |k: &str| crate::hotkey::same(k, keys);
        self.hotkeys
            .iter()
            .find(|(id, k)| id.as_str() != except && same(k))
            .map(|(id, _)| id.clone())
            .or_else(|| {
                self.macros
                    .iter()
                    .find(|m| m.id != except && same(&m.hotkey))
                    .map(|m| m.id.clone())
            })
    }

    /// Every hotkey that should be registered: (owner id, keys).
    pub fn active_hotkeys(&self) -> Vec<(String, String)> {
        let builtin = self
            .hotkeys
            .iter()
            .filter(|(_, k)| !k.is_empty())
            .map(|(id, k)| (id.clone(), k.clone()));
        let macros = self
            .macros
            .iter()
            .filter(|m| m.enabled && !m.hotkey.is_empty())
            .map(|m| (m.id.clone(), m.hotkey.clone()));
        builtin.chain(macros).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macros::{MacroStep, StepKind};

    fn mac(id: &str, hotkey: &str, enabled: bool) -> Macro {
        Macro {
            id: id.into(),
            name: id.into(),
            hotkey: hotkey.into(),
            repeat: 1,
            speed: 1.0,
            enabled,
            steps: vec![],
        }
    }

    #[test]
    fn defaults_have_builtin_hotkeys_and_no_macros() {
        let c = Config::default();
        assert_eq!(c.hotkeys.len(), 3);
        assert_eq!(c.hotkeys[HK_MIC_MUTE], "Ctrl+Alt+H");
        assert!(c.macros.is_empty());
        assert!(c.audio.checked_apps.is_empty());
        assert!(c.settings.close_to_tray);
    }

    #[test]
    fn cleared_hotkey_stays_cleared() {
        let mut c = Config::default();
        c.hotkeys.insert(HK_OPEN.into(), String::new());
        let json = serde_json::to_string(&c).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        let mut back = back;
        back.fill_defaults();
        assert_eq!(back.hotkeys[HK_OPEN], "");
    }

    #[test]
    fn partial_json_fills_defaults() {
        let c: Config = serde_json::from_str(r#"{"settings":{"beep":false}}"#).unwrap();
        assert!(!c.settings.beep);
        assert!(c.settings.osd);
        assert_eq!(c.hotkeys.len(), 3);
    }

    #[test]
    fn language_defaults_to_english_and_keeps_old_files() {
        assert_eq!(Config::default().settings.language, Language::En);
        // saved before the setting existed
        let c: Config = serde_json::from_str(r#"{"settings":{"theme":"dark"},"macros":[]}"#).unwrap();
        assert_eq!(c.settings.language, Language::En);
        assert_eq!(c.settings.theme, Theme::Dark);
    }

    #[test]
    fn unknown_language_keeps_the_rest_of_the_config() {
        let json = r#"{"settings":{"language":"xx","beep":false},
            "macros":[{"id":"m1","name":"M","hotkey":"F8","repeat":1,"speed":1.0,"enabled":true,"steps":[]}]}"#;
        let c: Config = serde_json::from_str(json).unwrap();
        assert_eq!(c.settings.language, Language::En);
        assert!(!c.settings.beep);
        assert_eq!(c.macros.len(), 1);
    }

    #[test]
    fn portuguese_is_saved_as_pt_br() {
        let mut c = Config::default();
        c.settings.language = Language::PtBr;
        let json = serde_json::to_string(&c).unwrap();
        assert!(json.contains(r#""language":"pt-BR""#), "{json}");
        assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), c);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("tweakr-test-{}", std::process::id()));
        let path = dir.join("config.json");
        let mut c = Config::default();
        c.audio.checked_apps.insert("spotify.exe".into());
        let mut m = mac("m1", "F8", true);
        let mut s = MacroStep::new("s1", StepKind::Text, 10);
        s.text = Some("olá".into());
        m.steps.push(s);
        c.macros.push(m);
        c.save(&path).unwrap();
        assert_eq!(Config::load(&path), c);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn broken_file_gives_defaults() {
        let dir = std::env::temp_dir().join(format!("tweakr-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(Config::load(&path), Config::default());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn owner_finds_conflicts_across_hotkeys_and_macros() {
        let mut c = Config::default();
        c.macros.push(mac("m1", "F8", true));
        assert_eq!(c.hotkey_owner("Ctrl+Alt+H", "m1").as_deref(), Some(HK_MIC_MUTE));
        assert_eq!(c.hotkey_owner("alt+ctrl+h", "x").as_deref(), Some(HK_MIC_MUTE));
        assert_eq!(c.hotkey_owner("F8", HK_OPEN).as_deref(), Some("m1"));
        assert_eq!(c.hotkey_owner("F8", "m1"), None);
        assert_eq!(c.hotkey_owner("", "x"), None);
    }

    #[test]
    fn active_skips_empty_and_disabled() {
        let mut c = Config::default();
        c.hotkeys.insert(HK_OPEN.into(), String::new());
        c.macros.push(mac("on", "F8", true));
        c.macros.push(mac("off", "F9", false));
        c.macros.push(mac("nokey", "", true));
        let ids: Vec<_> = c.active_hotkeys().into_iter().map(|(id, _)| id).collect();
        assert_eq!(
            ids,
            vec![HK_APP_MUTE.to_string(), HK_MIC_MUTE.to_string(), "on".to_string()]
        );
    }
}
