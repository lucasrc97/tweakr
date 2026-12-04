//! Key names (the same ones the UI writes) and Windows virtual-key codes.

/// (name, virtual key, extended key flag)
const TABLE: &[(&str, u16, bool)] = &[
    ("Ctrl", 0x11, false),
    ("Alt", 0x12, false),
    ("Shift", 0x10, false),
    ("Win", 0x5B, true),
    ("Backspace", 0x08, false),
    ("Tab", 0x09, false),
    ("Enter", 0x0D, false),
    ("NumEnter", 0x0D, true),
    ("Pause", 0x13, false),
    ("CapsLock", 0x14, false),
    ("Escape", 0x1B, false),
    ("Space", 0x20, false),
    ("PageUp", 0x21, true),
    ("PageDown", 0x22, true),
    ("End", 0x23, true),
    ("Home", 0x24, true),
    ("Left", 0x25, true),
    ("Up", 0x26, true),
    ("Right", 0x27, true),
    ("Down", 0x28, true),
    ("PrintScreen", 0x2C, true),
    ("Insert", 0x2D, true),
    ("Delete", 0x2E, true),
    ("ContextMenu", 0x5D, true),
    ("NumMultiply", 0x6A, false),
    ("NumAdd", 0x6B, false),
    ("NumSubtract", 0x6D, false),
    ("NumDecimal", 0x6E, false),
    ("NumDivide", 0x6F, true),
    ("NumLock", 0x90, true),
    ("ScrollLock", 0x91, false),
    ("Semicolon", 0xBA, false),
    ("Equal", 0xBB, false),
    ("Comma", 0xBC, false),
    ("Minus", 0xBD, false),
    ("Period", 0xBE, false),
    ("Slash", 0xBF, false),
    ("Backquote", 0xC0, false),
    ("IntlRo", 0xC1, false),
    ("NumComma", 0xC2, false),
    ("BracketLeft", 0xDB, false),
    ("Backslash", 0xDC, false),
    ("BracketRight", 0xDD, false),
    ("Quote", 0xDE, false),
    ("IntlBackslash", 0xE2, false),
];

pub const MODIFIERS: [&str; 4] = ["Ctrl", "Alt", "Shift", "Win"];

/// Virtual key and extended flag for a key name. Case-insensitive.
pub fn vk(name: &str) -> Option<(u16, bool)> {
    let n = name.trim();
    if n.len() == 1 {
        let c = n.chars().next()?.to_ascii_uppercase();
        if c.is_ascii_uppercase() || c.is_ascii_digit() {
            return Some((c as u16, false));
        }
    }
    let up = n.to_ascii_uppercase();
    if let Some(f) = up.strip_prefix('F').and_then(|d| d.parse::<u16>().ok())
        && (1..=24).contains(&f)
    {
        return Some((0x70 + f - 1, false));
    }
    if let Some(d) = up.strip_prefix("NUM").and_then(|d| d.parse::<u16>().ok())
        && d <= 9
    {
        return Some((0x60 + d, false));
    }
    TABLE
        .iter()
        .find(|(k, _, _)| k.eq_ignore_ascii_case(n))
        .map(|(_, v, e)| (*v, *e))
}

/// Name for a virtual key seen by the keyboard hook (left/right variants
/// collapse into one modifier name). None for keys Tweakr does not record.
pub fn name(vk: u16, extended: bool) -> Option<String> {
    match vk {
        0x41..=0x5A | 0x30..=0x39 => return Some((vk as u8 as char).to_string()),
        0x70..=0x87 => return Some(format!("F{}", vk - 0x70 + 1)),
        0x60..=0x69 => return Some(format!("Num{}", vk - 0x60)),
        0xA0 | 0xA1 => return Some("Shift".into()),
        0xA2 | 0xA3 => return Some("Ctrl".into()),
        0xA4 | 0xA5 => return Some("Alt".into()),
        0x5C => return Some("Win".into()),
        0x0D if extended => return Some("NumEnter".into()),
        _ => {}
    }
    TABLE
        .iter()
        .find(|(k, v, _)| *v == vk && *k != "NumEnter")
        .map(|(k, _, _)| k.to_string())
}

pub fn is_modifier(vk: u16) -> bool {
    matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_common_keys() {
        for n in [
            "A",
            "Z",
            "0",
            "9",
            "F1",
            "F24",
            "Num0",
            "Num9",
            "Enter",
            "Up",
            "Delete",
            "Semicolon",
            "NumAdd",
        ] {
            let (v, e) = vk(n).unwrap_or_else(|| panic!("{n}"));
            assert_eq!(name(v, e).as_deref(), Some(n), "{n}");
        }
    }

    #[test]
    fn modifiers_collapse_left_right() {
        assert_eq!(name(0xA2, false).as_deref(), Some("Ctrl"));
        assert_eq!(name(0xA5, true).as_deref(), Some("Alt"));
        assert!(is_modifier(0xA1));
        assert!(!is_modifier(0x41));
    }

    #[test]
    fn extended_flags() {
        assert_eq!(vk("Up"), Some((0x26, true)));
        assert_eq!(vk("Enter"), Some((0x0D, false)));
        assert_eq!(vk("NumEnter"), Some((0x0D, true)));
        assert_eq!(vk("nope"), None);
        assert_eq!(vk("F25"), None);
    }
}
