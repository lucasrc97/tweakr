//! Macro model shared by the recorder, the player and the UI.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    /// A key or key combination, e.g. `["Ctrl", "C"]`.
    Key,
    /// A mouse click at a screen position, or a wheel scroll.
    Mouse,
    /// Only waits `delay_ms`.
    Wait,
    /// Types `text` as Unicode characters.
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroStep {
    pub id: String,
    pub kind: StepKind,
    /// Wait before running this step.
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<MouseButton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
    /// Wheel notches: positive = up, negative = down. Set for scroll steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll: Option<i32>,
}

impl MacroStep {
    pub fn new(id: impl Into<String>, kind: StepKind, delay_ms: u32) -> Self {
        Self {
            id: id.into(),
            kind,
            delay_ms,
            text: None,
            keys: None,
            button: None,
            x: None,
            y: None,
            scroll: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Macro {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub hotkey: String,
    /// How many times to run. 0 = until stopped.
    #[serde(default = "one")]
    pub repeat: u32,
    /// Playback speed multiplier, clamped to 0.25..=4.
    #[serde(default = "one_f")]
    pub speed: f32,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub steps: Vec<MacroStep>,
}

fn one() -> u32 {
    1
}
fn one_f() -> f32 {
    1.0
}
fn yes() -> bool {
    true
}

impl Macro {
    pub fn speed(&self) -> f32 {
        if self.speed.is_finite() {
            self.speed.clamp(0.25, 4.0)
        } else {
            1.0
        }
    }
}
