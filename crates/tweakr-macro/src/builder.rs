//! Turns raw keyboard/mouse events into editable macro steps.
//!
//! - typed characters are merged into one Text step;
//! - shortcuts (with Ctrl, Alt or Win) and keys without text become Key steps;
//! - a press + release of a mouse button becomes one click at the press position;
//! - wheel ticks close together are merged into one scroll step;
//! - Esc without modifiers ends the recording and is not recorded.

use tweakr_core::{MacroStep, MouseButton, StepKind};

use crate::keys;

#[derive(Debug, Clone, PartialEq)]
pub enum Raw {
    KeyDown {
        vk: u16,
        extended: bool,
        text: Option<String>,
    },
    KeyUp {
        vk: u16,
    },
    Button {
        button: MouseButton,
        down: bool,
        x: i32,
        y: i32,
    },
    Wheel {
        notches: i32,
    },
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Nothing visible changed.
    Same,
    /// The step list changed.
    Changed,
    /// Esc was pressed: stop recording.
    Stop,
}

#[derive(Default, Clone, Copy)]
struct Mods {
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
}

const WHEEL_MERGE_MS: u64 = 400;

#[derive(Default)]
pub struct Builder {
    pub steps: Vec<MacroStep>,
    last_t: Option<u64>,
    mods: Mods,
    press: Option<(MouseButton, i32, i32, u64)>,
    wheel_t: Option<u64>,
    seq: u32,
    prefix: String,
}

fn printable(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| !c.is_control())
}

impl Builder {
    /// `prefix` keeps step ids unique between recordings.
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            ..Default::default()
        }
    }

    fn delay(&mut self, t: u64) -> u32 {
        let d = self.last_t.map_or(0, |l| t.saturating_sub(l));
        self.last_t = Some(t);
        d.min(u32::MAX as u64) as u32
    }

    fn step(&mut self, kind: StepKind, t: u64) -> &mut MacroStep {
        self.seq += 1;
        let delay = self.delay(t);
        let id = format!("{}-{}", self.prefix, self.seq);
        self.steps.push(MacroStep::new(id, kind, delay));
        self.steps.last_mut().unwrap()
    }

    fn set_mod(&mut self, vk: u16, down: bool) {
        match vk {
            0x10 | 0xA0 | 0xA1 => self.mods.shift = down,
            0x11 | 0xA2 | 0xA3 => self.mods.ctrl = down,
            0x12 | 0xA4 | 0xA5 => self.mods.alt = down,
            0x5B | 0x5C => self.mods.win = down,
            _ => {}
        }
    }

    /// Feeds one event that happened `t` ms after the recording started.
    pub fn push(&mut self, ev: Raw, t: u64) -> Outcome {
        match ev {
            Raw::KeyUp { vk } => {
                self.set_mod(vk, false);
                Outcome::Same
            }
            Raw::KeyDown { vk, extended, text } => {
                if keys::is_modifier(vk) {
                    self.set_mod(vk, true);
                    return Outcome::Same;
                }
                let m = self.mods;
                if vk == 0x1B && !(m.ctrl || m.alt || m.shift || m.win) {
                    return Outcome::Stop;
                }
                // AltGr arrives as Ctrl+Alt and still types a character (e.g. "/" on ABNT2, "@" on German).
                let altgr = m.ctrl && m.alt;
                let shortcut = (m.ctrl || m.alt || m.win) && !altgr;
                if let Some(s) = text.filter(|s| printable(s) && !shortcut) {
                    if let Some(last) = self.steps.last_mut().filter(|l| l.kind == StepKind::Text) {
                        last.text.get_or_insert_with(String::new).push_str(&s);
                        self.last_t = Some(t);
                    } else {
                        self.step(StepKind::Text, t).text = Some(s);
                    }
                    return Outcome::Changed;
                }
                let Some(name) = keys::name(vk, extended) else {
                    return Outcome::Same;
                };
                let mut combo: Vec<String> = Vec::new();
                for (on, n) in [(m.ctrl, "Ctrl"), (m.alt, "Alt"), (m.shift, "Shift"), (m.win, "Win")] {
                    if on {
                        combo.push(n.into());
                    }
                }
                combo.push(name);
                self.step(StepKind::Key, t).keys = Some(combo);
                Outcome::Changed
            }
            Raw::Button {
                button,
                down: true,
                x,
                y,
            } => {
                self.press = Some((button, x, y, t));
                Outcome::Same
            }
            Raw::Button {
                button, down: false, ..
            } => match self.press.take() {
                Some((b, x, y, t0)) if b == button => {
                    let s = self.step(StepKind::Mouse, t0);
                    s.button = Some(button);
                    s.x = Some(x);
                    s.y = Some(y);
                    Outcome::Changed
                }
                _ => Outcome::Same,
            },
            Raw::Wheel { notches } => {
                let merge = self.wheel_t.is_some_and(|w| t.saturating_sub(w) < WHEEL_MERGE_MS);
                self.wheel_t = Some(t);
                if merge && let Some(last) = self.steps.last_mut().filter(|l| l.scroll.is_some()) {
                    *last.scroll.as_mut().unwrap() += notches;
                    self.last_t = Some(t);
                    return Outcome::Changed;
                }
                self.step(StepKind::Mouse, t).scroll = Some(notches);
                Outcome::Changed
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn down(vk: u16, text: Option<&str>) -> Raw {
        Raw::KeyDown {
            vk,
            extended: false,
            text: text.map(String::from),
        }
    }
    fn up(vk: u16) -> Raw {
        Raw::KeyUp { vk }
    }

    #[test]
    fn typing_merges_into_one_text_step() {
        let mut b = Builder::new("r");
        b.push(down(0x4F, Some("o")), 100);
        b.push(up(0x4F), 120);
        b.push(down(0x4C, Some("l")), 200);
        b.push(down(0xA0, None), 250); // shift
        b.push(down(0x41, Some("Á")), 300);
        assert_eq!(b.steps.len(), 1);
        assert_eq!(b.steps[0].kind, StepKind::Text);
        assert_eq!(b.steps[0].text.as_deref(), Some("olÁ"));
        assert_eq!(b.steps[0].delay_ms, 0);
    }

    #[test]
    fn shortcuts_become_key_steps_with_delays() {
        let mut b = Builder::new("r");
        b.push(down(0xA2, None), 0); // ctrl
        b.push(down(0x43, Some("\u{3}")), 50); // ctrl+c gives a control char
        b.push(up(0x43), 60);
        b.push(up(0xA2), 70);
        b.push(down(0x0D, Some("\r")), 500); // enter
        let keys: Vec<_> = b.steps.iter().map(|s| s.keys.clone().unwrap()).collect();
        assert_eq!(keys, vec![vec!["Ctrl".to_string(), "C".into()], vec!["Enter".into()]]);
        assert_eq!(b.steps[1].delay_ms, 450);
    }

    #[test]
    fn altgr_still_types_text() {
        let mut b = Builder::new("r");
        b.push(down(0xA2, None), 0);
        b.push(down(0xA5, None), 0);
        b.push(down(0x51, Some("/")), 10);
        assert_eq!(b.steps[0].kind, StepKind::Text);
        assert_eq!(b.steps[0].text.as_deref(), Some("/"));
    }

    #[test]
    fn shift_with_non_text_key_is_recorded() {
        let mut b = Builder::new("r");
        b.push(down(0xA0, None), 0);
        b.push(
            Raw::KeyDown {
                vk: 0x26,
                extended: true,
                text: None,
            },
            10,
        );
        assert_eq!(
            b.steps[0].keys.as_deref(),
            Some(&["Shift".to_string(), "Up".into()][..])
        );
    }

    #[test]
    fn esc_stops_without_recording() {
        let mut b = Builder::new("r");
        assert_eq!(b.push(down(0x1B, None), 0), Outcome::Stop);
        assert!(b.steps.is_empty());
    }

    #[test]
    fn click_uses_press_position_and_time() {
        let mut b = Builder::new("r");
        b.push(down(0x41, Some("a")), 0);
        b.push(
            Raw::Button {
                button: MouseButton::Left,
                down: true,
                x: 10,
                y: 20,
            },
            300,
        );
        b.push(
            Raw::Button {
                button: MouseButton::Left,
                down: false,
                x: 99,
                y: 99,
            },
            380,
        );
        let s = &b.steps[1];
        assert_eq!(
            (s.kind, s.button, s.x, s.y, s.delay_ms),
            (StepKind::Mouse, Some(MouseButton::Left), Some(10), Some(20), 300)
        );
    }

    #[test]
    fn release_of_other_button_is_ignored() {
        let mut b = Builder::new("r");
        b.push(
            Raw::Button {
                button: MouseButton::Left,
                down: true,
                x: 1,
                y: 1,
            },
            0,
        );
        assert_eq!(
            b.push(
                Raw::Button {
                    button: MouseButton::Right,
                    down: false,
                    x: 1,
                    y: 1
                },
                5
            ),
            Outcome::Same
        );
        assert!(b.steps.is_empty());
    }

    #[test]
    fn wheel_ticks_merge() {
        let mut b = Builder::new("r");
        b.push(Raw::Wheel { notches: -1 }, 0);
        b.push(Raw::Wheel { notches: -1 }, 100);
        b.push(Raw::Wheel { notches: -1 }, 200);
        b.push(Raw::Wheel { notches: 1 }, 2000);
        assert_eq!(b.steps.len(), 2);
        assert_eq!(b.steps[0].scroll, Some(-3));
        assert_eq!(b.steps[1].scroll, Some(1));
    }

    #[test]
    fn ids_are_unique() {
        let mut b = Builder::new("x");
        b.push(down(0x0D, None), 0);
        b.push(down(0x0D, None), 1);
        assert_ne!(b.steps[0].id, b.steps[1].id);
    }
}
