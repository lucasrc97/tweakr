//! Converts macro steps into a flat list of inputs to send.

use tweakr_core::{Macro, MacroStep, MouseButton, StepKind};

use crate::keys;

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Key {
        vk: u16,
        extended: bool,
        up: bool,
    },
    /// One UTF-16 unit, sent as press + release.
    Unicode(u16),
    MoveTo {
        x: i32,
        y: i32,
    },
    Button {
        button: MouseButton,
        up: bool,
    },
    Wheel(i32),
    SleepMs(u32),
}

fn key(vk: u16, extended: bool, up: bool) -> Input {
    Input::Key { vk, extended, up }
}

/// Inputs for one step (without its delay). Errors name the bad step.
pub fn step_inputs(s: &MacroStep) -> Result<Vec<Input>, String> {
    let mut out = Vec::new();
    match s.kind {
        StepKind::Wait => {}
        StepKind::Text => {
            for c in s.text.as_deref().unwrap_or("").chars() {
                match c {
                    '\n' => out.extend([key(0x0D, false, false), key(0x0D, false, true)]),
                    '\r' => {}
                    '\t' => out.extend([key(0x09, false, false), key(0x09, false, true)]),
                    _ => {
                        let mut buf = [0u16; 2];
                        out.extend(c.encode_utf16(&mut buf).iter().map(|u| Input::Unicode(*u)));
                    }
                }
            }
        }
        StepKind::Key => {
            let names = s.keys.as_deref().unwrap_or(&[]);
            if names.is_empty() {
                return Err("key step without keys".into());
            }
            let codes = names
                .iter()
                .map(|n| keys::vk(n).ok_or_else(|| format!("unknown key \"{n}\"")))
                .collect::<Result<Vec<_>, _>>()?;
            out.extend(codes.iter().map(|(v, e)| key(*v, *e, false)));
            out.extend(codes.iter().rev().map(|(v, e)| key(*v, *e, true)));
        }
        StepKind::Mouse => {
            if let Some(n) = s.scroll {
                out.push(Input::Wheel(n * 120));
            } else {
                let b = s.button.unwrap_or(MouseButton::Left);
                if let (false, Some(x), Some(y)) = (s.at_cursor, s.x, s.y) {
                    out.push(Input::MoveTo { x, y });
                }
                out.extend([
                    Input::Button { button: b, up: false },
                    Input::Button { button: b, up: true },
                ]);
            }
        }
    }
    Ok(out)
}

/// One full run of the macro, delays scaled by its speed.
pub fn plan(m: &Macro) -> Result<Vec<Input>, String> {
    let speed = m.speed();
    let mut out = Vec::new();
    for (i, s) in m.steps.iter().enumerate() {
        let wait = (s.delay_ms as f32 / speed).round() as u32;
        if wait > 0 {
            out.push(Input::SleepMs(wait));
        }
        out.extend(step_inputs(s).map_err(|e| format!("step {}: {e}", i + 1))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mac(steps: Vec<MacroStep>, speed: f32) -> Macro {
        Macro {
            id: "m".into(),
            name: "m".into(),
            hotkey: String::new(),
            repeat: 1,
            speed,
            enabled: true,
            steps,
        }
    }

    #[test]
    fn combo_presses_in_order_and_releases_in_reverse() {
        let mut s = MacroStep::new("1", StepKind::Key, 0);
        s.keys = Some(vec!["Ctrl".into(), "Shift".into(), "Up".into()]);
        let v = step_inputs(&s).unwrap();
        assert_eq!(
            v,
            vec![
                key(0x11, false, false),
                key(0x10, false, false),
                key(0x26, true, false),
                key(0x26, true, true),
                key(0x10, false, true),
                key(0x11, false, true)
            ]
        );
    }

    #[test]
    fn text_uses_unicode_and_enter_for_newlines() {
        let mut s = MacroStep::new("1", StepKind::Text, 0);
        s.text = Some("é\n😀".into());
        let v = step_inputs(&s).unwrap();
        assert_eq!(v[0], Input::Unicode(0xE9));
        assert_eq!(v[1], key(0x0D, false, false));
        assert_eq!(v[2], key(0x0D, false, true));
        assert_eq!(v.len(), 5); // emoji = surrogate pair
    }

    #[test]
    fn click_and_scroll() {
        let mut c = MacroStep::new("1", StepKind::Mouse, 0);
        c.button = Some(MouseButton::Right);
        c.x = Some(5);
        c.y = Some(6);
        assert_eq!(step_inputs(&c).unwrap()[0], Input::MoveTo { x: 5, y: 6 });
        let mut w = MacroStep::new("2", StepKind::Mouse, 0);
        w.scroll = Some(-2);
        assert_eq!(step_inputs(&w).unwrap(), vec![Input::Wheel(-240)]);
    }

    #[test]
    fn click_at_cursor_keeps_the_mouse_where_it_is() {
        let mut c = MacroStep::new("1", StepKind::Mouse, 0);
        c.button = Some(MouseButton::Back);
        c.x = Some(5);
        c.y = Some(6);
        c.at_cursor = true;
        assert_eq!(
            step_inputs(&c).unwrap(),
            vec![
                Input::Button {
                    button: MouseButton::Back,
                    up: false
                },
                Input::Button {
                    button: MouseButton::Back,
                    up: true
                },
            ]
        );
        // a click step added by hand has no position at all
        let mut h = MacroStep::new("2", StepKind::Mouse, 0);
        h.button = Some(MouseButton::Left);
        assert!(
            !step_inputs(&h)
                .unwrap()
                .iter()
                .any(|i| matches!(i, Input::MoveTo { .. }))
        );
    }

    #[test]
    fn speed_scales_delays_and_wait_steps() {
        let m = mac(
            vec![
                MacroStep::new("1", StepKind::Wait, 1000),
                MacroStep::new("2", StepKind::Wait, 0),
            ],
            2.0,
        );
        assert_eq!(plan(&m).unwrap(), vec![Input::SleepMs(500)]);
        let slow = mac(vec![MacroStep::new("1", StepKind::Wait, 100)], 0.1); // clamped to 0.25
        assert_eq!(plan(&slow).unwrap(), vec![Input::SleepMs(400)]);
    }

    #[test]
    fn bad_key_is_reported_with_step_number() {
        let mut s = MacroStep::new("1", StepKind::Key, 0);
        s.keys = Some(vec!["Ctrl".into(), "Banana".into()]);
        let err = plan(&mac(vec![MacroStep::new("0", StepKind::Wait, 1), s], 1.0)).unwrap_err();
        assert!(err.starts_with("step 2"), "{err}");
    }
}
