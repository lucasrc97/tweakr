//! Tweakr core: persisted configuration, the macro model and hotkey helpers.
//! Platform independent, so it is unit-tested on any OS.

pub mod config;
pub mod hotkey;
pub mod language;
pub mod macros;
pub mod messages;
pub mod snippets;

pub use config::{AudioConfig, Config, HotkeyTarget, Settings, Theme};
pub use language::Language;
pub use macros::{Macro, MacroStep, MouseButton, StepKind};
pub use messages::{Messages, messages};
pub use snippets::{Snippet, SnippetsConfig};
