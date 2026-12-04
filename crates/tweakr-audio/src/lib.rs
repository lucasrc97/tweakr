//! Per-app volume and mute, device microphone mute (Windows Core Audio API).
//!
//! Port of the `audio/Audio.ahk` script. Rules kept from it:
//! - one row per executable, even when an app has several audio sessions;
//! - a row is muted only when all of its sessions are muted;
//! - microphone mute is applied to the device (like the Windows "Mute"
//!   button), so apps like Discord keep the microphone after unmuting;
//! - group toggles: if anything is live, mute all; if all are muted, unmute all.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    /// 0–100
    pub volume: u8,
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppItem {
    /// Lowercase executable name, e.g. "spotify.exe".
    pub id: String,
    /// Friendly name from the executable's FileDescription.
    pub name: String,
    pub volume: u8,
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AudioSnapshot {
    pub output: Option<Device>,
    pub apps: Vec<AppItem>,
    pub mics: Vec<Device>,
    /// Friendly names of apps capturing the microphone right now.
    pub mic_apps: Vec<String>,
}

/// "chrome.exe" -> "Chrome" (fallback when the .exe has no description).
pub fn simple_name(exe: &str) -> String {
    let stem = exe
        .strip_suffix(".exe")
        .or_else(|| exe.strip_suffix(".EXE"))
        .unwrap_or(exe);
    let mut c = stem.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Group rule: given the current mute state of every item, the new state.
/// None when there is nothing to toggle.
pub fn group_toggle(states: &[bool]) -> Option<bool> {
    if states.is_empty() {
        None
    } else {
        Some(!states.iter().all(|m| *m))
    }
}

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

#[cfg(not(windows))]
mod stub {
    use super::AudioSnapshot;
    use anyhow::{Result, bail};

    pub fn snapshot() -> Result<AudioSnapshot> {
        bail!("audio is only available on Windows")
    }
    pub fn set_output(_: Option<u8>, _: Option<bool>) -> Result<()> {
        bail!("audio is only available on Windows")
    }
    pub fn set_app(_: &str, _: Option<u8>, _: Option<bool>) -> Result<()> {
        bail!("audio is only available on Windows")
    }
    pub fn set_mic(_: &str, _: Option<u8>, _: Option<bool>) -> Result<()> {
        bail!("audio is only available on Windows")
    }
    pub fn toggle_mics() -> Result<Option<bool>> {
        bail!("audio is only available on Windows")
    }
    pub fn toggle_apps(_: impl Fn(&str) -> bool) -> Result<Option<bool>> {
        bail!("audio is only available on Windows")
    }
    pub fn mics_muted() -> Result<Option<bool>> {
        bail!("audio is only available on Windows")
    }
}
#[cfg(not(windows))]
pub use stub::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_names() {
        assert_eq!(simple_name("chrome.exe"), "Chrome");
        assert_eq!(simple_name("obs64.exe"), "Obs64");
        assert_eq!(simple_name(""), "");
    }

    #[test]
    fn group_toggle_rule() {
        assert_eq!(group_toggle(&[]), None);
        assert_eq!(group_toggle(&[false, true]), Some(true)); // something live -> mute all
        assert_eq!(group_toggle(&[true, true]), Some(false)); // all muted -> unmute all
        assert_eq!(group_toggle(&[false]), Some(true));
    }
}
