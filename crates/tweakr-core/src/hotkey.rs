//! Hotkey strings as the UI writes them ("Ctrl+Alt+G", "Win+Num1", "F8")
//! and conversion to the accelerator format of the global-shortcut plugin.

const MODS: [&str; 4] = ["Ctrl", "Alt", "Shift", "Win"];

/// Splits and normalizes: modifiers first in a fixed order, then the key.
/// Returns None when there is no key or more than one non-modifier key.
pub fn parts(keys: &str) -> Option<(Vec<&'static str>, String)> {
    let mut mods = Vec::new();
    let mut key = None;
    for raw in keys.split('+').map(str::trim).filter(|s| !s.is_empty()) {
        match MODS.iter().find(|m| m.eq_ignore_ascii_case(raw)) {
            Some(m) => mods.push(*m),
            None if raw.eq_ignore_ascii_case("control") => mods.push("Ctrl"),
            None if raw.eq_ignore_ascii_case("super") => mods.push("Win"),
            None => {
                if key.replace(raw.to_string()).is_some() {
                    return None;
                }
            }
        }
    }
    mods.sort_by_key(|m| MODS.iter().position(|x| x == m));
    mods.dedup();
    key.map(|k| (mods, k))
}

/// True when both strings describe the same combination.
pub fn same(a: &str, b: &str) -> bool {
    match (parts(a), parts(b)) {
        (Some((ma, ka)), Some((mb, kb))) => ma == mb && ka.eq_ignore_ascii_case(&kb),
        _ => false,
    }
}

/// "Win+Num1" -> "Super+Num1" (the plugin's name for the Windows key).
pub fn to_accelerator(keys: &str) -> Option<String> {
    let (mods, key) = parts(keys)?;
    let mut out: Vec<String> = mods
        .iter()
        .map(|m| if *m == "Win" { "Super".into() } else { m.to_string() })
        .collect();
    out.push(key);
    Some(out.join("+"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use global_hotkey::hotkey::HotKey;

    #[test]
    fn normalizes_order_and_case() {
        assert_eq!(parts("alt+ctrl+g"), Some((vec!["Ctrl", "Alt"], "g".into())));
        assert!(same("Ctrl+Alt+G", "alt+CTRL+g"));
        assert!(!same("Ctrl+G", "Ctrl+Alt+G"));
        assert_eq!(parts("Ctrl+Alt"), None);
        assert_eq!(parts("Ctrl+A+B"), None);
    }

    #[test]
    fn every_ui_key_name_is_accepted_by_the_plugin() {
        let samples = [
            "Ctrl+Alt+G",
            "Ctrl+Shift+1",
            "F8",
            "F24",
            "Win+Num1",
            "Ctrl+NumAdd",
            "Alt+Up",
            "Ctrl+PageDown",
            "Ctrl+Semicolon",
            "Ctrl+Backquote",
            "Shift+Space",
            "Ctrl+Enter",
            "Alt+Backspace",
            "Ctrl+Delete",
            "Ctrl+Escape",
            "Ctrl+Tab",
            "Ctrl+Minus",
            "Ctrl+Equal",
            "Ctrl+BracketLeft",
            "Ctrl+Quote",
        ];
        for s in samples {
            let acc = to_accelerator(s).unwrap();
            assert!(acc.parse::<HotKey>().is_ok(), "{s} -> {acc} was rejected");
        }
    }
}
