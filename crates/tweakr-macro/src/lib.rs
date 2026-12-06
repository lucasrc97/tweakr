//! Macro recording (low-level keyboard/mouse hooks) and playback (SendInput).

pub mod builder;
pub mod compose;
pub mod keys;
pub mod mouse_hotkeys;
pub mod plan;

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{Player, RecEvent, Recorder};
