//! Tweakr core: persisted configuration, the macro model and hotkey helpers.
//! Platform independent, so it is unit-tested on any OS.

pub mod config;
pub mod hotkey;
pub mod macros;

pub use config::{AudioConfig, Config, HotkeyTarget, Settings, Theme};
pub use macros::{Macro, MacroStep, MouseButton, StepKind};
