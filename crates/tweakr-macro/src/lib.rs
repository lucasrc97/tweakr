//! Keyboard and mouse input on Windows: macro recording (low-level hooks) and
//! playback (SendInput), mouse side-button hotkeys and the snippet expander.

pub mod builder;
pub mod compose;
pub mod keys;
pub mod mouse_hotkeys;
pub mod plan;

#[cfg(windows)]
pub mod expander;
#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{Player, RecEvent, Recorder};
