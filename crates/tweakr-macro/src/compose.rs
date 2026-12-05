//! Dead keys on any keyboard layout (´ ` ^ ~ ¨ ˚ ˇ ¸ ˛ ˝ ˘ ¯ ˙ ΄ ΅ …): the
//! keyboard hook reads each key without changing the keyboard state, so
//! accents are composed here: "´" then "a" -> "á", "ˇ" then "s" -> "š".

use unicode_normalization::UnicodeNormalization;

/// What a key press produced.
#[derive(Debug, Clone, PartialEq)]
pub enum Translation {
    /// A dead key; the character is its spacing form, e.g. '´'.
    Dead(char),
    /// Ordinary text.
    Text(String),
    /// The key produces no text (arrows, F-keys…).
    None,
}

#[derive(Default)]
pub struct Composer {
    pending: Option<char>,
}

/// Combining mark(s) for the spacing character a dead key reports.
fn combining(dead: char) -> Option<&'static str> {
    Some(match dead {
        '´' | '\'' | 'ˊ' => "\u{301}", // acute
        '`' | 'ˋ' => "\u{300}",        // grave
        '^' | 'ˆ' => "\u{302}",        // circumflex
        '~' | '˜' => "\u{303}",        // tilde
        '¨' | '"' => "\u{308}",        // diaeresis
        '¯' | 'ˉ' => "\u{304}",        // macron
        '˘' => "\u{306}",              // breve
        '˙' => "\u{307}",              // dot above
        '˚' | '°' => "\u{30A}",        // ring above
        '˝' => "\u{30B}",              // double acute
        'ˇ' => "\u{30C}",              // caron
        '¸' => "\u{327}",              // cedilla
        '˛' => "\u{328}",              // ogonek
        '΄' => "\u{301}",              // Greek tonos
        '΅' => "\u{308}\u{301}",       // Greek dialytika tonos
        _ => return None,
    })
}

/// Blocks where Windows layouts produce precomposed letters from dead keys:
/// Latin-1, Latin Extended-A/B, Greek and Cyrillic. Rarer compositions
/// (e.g. ´ + k = ḱ) are not produced by Windows, so they stay separate.
fn layout_char(c: char) -> bool {
    matches!(c as u32, 0x00C0..=0x024F | 0x0370..=0x03FF | 0x0400..=0x04FF)
}

fn compose(dead: char, base: char) -> Option<char> {
    // ABNT2 and US-International: ´ + c = ç
    if dead == '´' || dead == '\'' {
        match base {
            'c' => return Some('ç'),
            'C' => return Some('Ç'),
            _ => {}
        }
    }
    let marks = combining(dead)?;
    let mut it = std::iter::once(base).chain(marks.chars()).nfc();
    let c = it.next()?;
    (c != base && it.next().is_none() && layout_char(c)).then_some(c)
}

impl Composer {
    /// Text to record for this key press, if any.
    pub fn feed(&mut self, t: Translation) -> Option<String> {
        match t {
            Translation::Dead(c) => self.pending.replace(c).map(String::from),
            Translation::None => None,
            Translation::Text(s) => {
                let Some(dead) = self.pending.take() else {
                    return Some(s);
                };
                if s == " " {
                    return Some(dead.to_string()); // dead key + space = the accent itself
                }
                let mut chars = s.chars();
                let first = chars.next()?;
                let composed: String = compose(dead, first)
                    .map(String::from)
                    .unwrap_or_else(|| format!("{dead}{first}"));
                Some(composed + chars.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Translation::*;

    fn run(seq: Vec<Translation>) -> String {
        let mut c = Composer::default();
        seq.into_iter().filter_map(|t| c.feed(t)).collect()
    }

    fn pair(dead: char, base: &str) -> String {
        run(vec![Dead(dead), Text(base.into())])
    }

    #[test]
    fn composes_portuguese_accents() {
        assert_eq!(pair('´', "a"), "á");
        assert_eq!(run(vec![Dead('~'), Text("a".into()), Text("o".into())]), "ão");
        assert_eq!(pair('^', "E"), "Ê");
        assert_eq!(pair('`', "a"), "à");
        assert_eq!(pair('¨', "u"), "ü");
        assert_eq!(pair('´', "c"), "ç");
    }

    #[test]
    fn composes_us_international() {
        assert_eq!(pair('\'', "e"), "é");
        assert_eq!(pair('"', "o"), "ö");
        assert_eq!(pair('\'', "C"), "Ç");
    }

    #[test]
    fn composes_european_layouts() {
        assert_eq!(pair('ˇ', "s"), "š"); // Czech, Slovak, Slovenian…
        assert_eq!(pair('ˇ', "C"), "Č");
        assert_eq!(pair('˚', "a"), "å"); // Nordic
        assert_eq!(pair('°', "u"), "ů"); // Czech
        assert_eq!(pair('˛', "a"), "ą"); // Polish, Lithuanian
        assert_eq!(pair('˙', "z"), "ż");
        assert_eq!(pair('˝', "o"), "ő"); // Hungarian
        assert_eq!(pair('¸', "s"), "ş"); // Turkish, Romanian
        assert_eq!(pair('¸', "c"), "ç"); // French (Canada)
        assert_eq!(pair('˘', "a"), "ă");
        assert_eq!(pair('¯', "a"), "ā"); // Latvian, Māori
        assert_eq!(pair('~', "n"), "ñ"); // Spanish
        assert_eq!(pair('^', "o"), "ô"); // French, German
    }

    #[test]
    fn composes_greek() {
        assert_eq!(pair('΄', "α"), "ά");
        assert_eq!(pair('΄', "Ω"), "Ώ");
        assert_eq!(pair('¨', "ι"), "ϊ");
        assert_eq!(pair('΅', "ι"), "ΐ");
    }

    #[test]
    fn no_composition_keeps_both() {
        assert_eq!(pair('´', "k"), "´k");
        assert_eq!(pair('ˇ', "1"), "ˇ1");
        assert_eq!(pair('~', " "), "~");
        assert_eq!(run(vec![Dead('´'), Dead('´')]), "´");
    }

    #[test]
    fn plain_text_passes() {
        assert_eq!(run(vec![Text("o".into()), None, Text("i".into())]), "oi");
    }
}
