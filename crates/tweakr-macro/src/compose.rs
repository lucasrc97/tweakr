//! Dead keys (´ ` ~ ^ ¨ on ABNT2 and US-International): the keyboard hook
//! reads each key without changing the keyboard state, so accents are
//! composed here: "´" then "a" -> "á".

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

fn combining(dead: char) -> Option<char> {
    Some(match dead {
        '´' | '\'' => '\u{301}',
        '`' => '\u{300}',
        '~' | '˜' => '\u{303}',
        '^' | 'ˆ' => '\u{302}',
        '¨' | '"' => '\u{308}',
        _ => return None,
    })
}

/// Characters a dead key can produce on Windows layouts (others stay separate).
const ALLOWED: &str = "áéíóúýÁÉÍÓÚÝàèìòùÀÈÌÒÙâêîôûÂÊÎÔÛãõñÃÕÑäëïöüÿÄËÏÖÜ";

fn compose(dead: char, base: char) -> Option<char> {
    // ABNT2: ´ + c = ç
    if dead == '´' || dead == '\'' {
        match base {
            'c' => return Some('ç'),
            'C' => return Some('Ç'),
            _ => {}
        }
    }
    let m = combining(dead)?;
    let mut it = [base, m].into_iter().nfc();
    let c = it.next()?;
    (it.next().is_none() && ALLOWED.contains(c)).then_some(c)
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

    #[test]
    fn composes_portuguese_accents() {
        assert_eq!(run(vec![Dead('´'), Text("a".into())]), "á");
        assert_eq!(run(vec![Dead('~'), Text("a".into()), Text("o".into())]), "ão");
        assert_eq!(run(vec![Dead('^'), Text("E".into())]), "Ê");
        assert_eq!(run(vec![Dead('`'), Text("a".into())]), "à");
        assert_eq!(run(vec![Dead('¨'), Text("u".into())]), "ü");
        assert_eq!(run(vec![Dead('´'), Text("c".into())]), "ç");
    }

    #[test]
    fn no_composition_keeps_both() {
        assert_eq!(run(vec![Dead('´'), Text("k".into())]), "´k");
        assert_eq!(run(vec![Dead('~'), Text(" ".into())]), "~");
        assert_eq!(run(vec![Dead('´'), Dead('´')]), "´");
    }

    #[test]
    fn plain_text_passes() {
        assert_eq!(run(vec![Text("o".into()), None, Text("i".into())]), "oi");
    }
}
