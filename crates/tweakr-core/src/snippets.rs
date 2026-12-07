//! Text snippets: typing a trigger (e.g. ":email") replaces it with a text.
//!
//! Everything here is platform independent: the model, the trigger rules, the
//! template variables and the buffer of recently typed characters. The keyboard
//! hook and the insertion live in `tweakr-macro`.

use std::collections::{BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

/// Longest trigger, in characters.
pub const MAX_TRIGGER: usize = 64;
/// Shortest trigger, in characters.
pub const MIN_TRIGGER: usize = 2;
/// Longer texts are pasted instead of typed.
pub const TYPE_LIMIT: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Snippet {
    pub id: String,
    pub trigger: String,
    /// The replacement, with optional variables such as `{date}`.
    pub text: String,
    pub enabled: bool,
}

impl Default for Snippet {
    fn default() -> Self {
        Self {
            id: String::new(),
            trigger: String::new(),
            text: String::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SnippetsConfig {
    /// Turns every snippet on or off at once.
    pub enabled: bool,
    /// Executables (lowercase, e.g. "keepass.exe") where snippets never expand.
    pub excluded_apps: BTreeSet<String>,
    pub snippets: Vec<Snippet>,
}

impl Default for SnippetsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            excluded_apps: BTreeSet::new(),
            snippets: Vec::new(),
        }
    }
}

/// Lowercase executable name as Windows reports it; "" when there is nothing usable.
/// A full path is cut to the file name, and ".exe" is added when there is no extension.
pub fn normalize_app(name: &str) -> String {
    let n = name.trim().to_lowercase();
    let n = n.rsplit(['\\', '/']).next().unwrap_or("").trim();
    if n.is_empty() || n.contains('.') {
        n.to_string()
    } else {
        format!("{n}.exe")
    }
}

// ---------- trigger rules ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TriggerError {
    TooShort,
    TooLong,
    /// Spaces, tabs and line breaks end a word, so a trigger can't contain them.
    Whitespace,
    /// Another snippet has the same trigger.
    Duplicate(String),
    /// The first trigger is typed, and expands, before the second one is complete.
    Hides {
        first: String,
        second: String,
    },
}

/// True when typing `long` would complete `short` before `long` ends.
fn hides(short: &str, long: &str) -> bool {
    let mut chars = long.chars();
    chars.next_back();
    chars.as_str().contains(short)
}

/// Checks `trigger` on its own and against the other snippets' triggers.
pub fn check_trigger<'a>(trigger: &str, others: impl IntoIterator<Item = &'a str>) -> Result<(), TriggerError> {
    let n = trigger.chars().count();
    if trigger.chars().any(char::is_whitespace) {
        return Err(TriggerError::Whitespace);
    }
    if n < MIN_TRIGGER {
        return Err(TriggerError::TooShort);
    }
    if n > MAX_TRIGGER {
        return Err(TriggerError::TooLong);
    }
    for o in others {
        if o.is_empty() {
            continue;
        }
        if o == trigger {
            return Err(TriggerError::Duplicate(o.to_string()));
        }
        if hides(o, trigger) {
            return Err(TriggerError::Hides {
                first: o.to_string(),
                second: trigger.to_string(),
            });
        }
        if hides(trigger, o) {
            return Err(TriggerError::Hides {
                first: trigger.to_string(),
                second: o.to_string(),
            });
        }
    }
    Ok(())
}

impl SnippetsConfig {
    /// Checks `s`'s trigger against every other snippet.
    pub fn check(&self, s: &Snippet) -> Result<(), TriggerError> {
        check_trigger(
            &s.trigger,
            self.snippets
                .iter()
                .filter(|o| o.id != s.id)
                .map(|o| o.trigger.as_str()),
        )
    }

    /// Snippets the expander should watch for, or none when expansion is off.
    pub fn active(&self) -> Vec<Snippet> {
        if !self.enabled {
            return Vec::new();
        }
        self.snippets
            .iter()
            .filter(|s| s.enabled && check_trigger(&s.trigger, []).is_ok())
            .cloned()
            .collect()
    }
}

// ---------- template ----------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text(String),
    Date,
    Time,
    DateTime,
    Clipboard,
    Cursor,
}

fn variable(name: &str) -> Option<Part> {
    Some(match name {
        "date" => Part::Date,
        "time" => Part::Time,
        "datetime" => Part::DateTime,
        "clipboard" => Part::Clipboard,
        "cursor" => Part::Cursor,
        _ => return None,
    })
}

/// Splits a snippet text into literal text and variables. `{{` and `}}` are
/// literal braces; an unknown `{name}` stays as it is.
pub fn parse(text: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut lit = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("{{") || rest.starts_with("}}") {
            lit.push(c);
            rest = &rest[2..];
            continue;
        }
        if c == '{'
            && let Some(end) = rest.find('}')
            && let Some(p) = variable(&rest[1..end])
        {
            if !lit.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut lit)));
            }
            parts.push(p);
            rest = &rest[end + 1..];
            continue;
        }
        lit.push(c);
        rest = &rest[c.len_utf8()..];
    }
    if !lit.is_empty() {
        parts.push(Part::Text(lit));
    }
    parts
}

/// True when the text uses `{clipboard}`, so the clipboard must be read first.
pub fn uses_clipboard(parts: &[Part]) -> bool {
    parts.contains(&Part::Clipboard)
}

/// Values the variables take when a snippet expands.
pub struct Values<'a> {
    pub date: &'a str,
    pub time: &'a str,
    pub clipboard: &'a str,
}

/// The text to insert, with line breaks as `\n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    pub text: String,
    /// How many characters the caret moves back from the end for `{cursor}`.
    pub back: usize,
}

/// Line breaks as `\n` only, so every count below agrees with the caret.
fn unix_newlines(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Fills the variables. Only the first `{cursor}` counts; the others are dropped.
pub fn render(parts: &[Part], v: &Values) -> Rendered {
    let mut text = String::new();
    let mut cursor_at = None;
    for p in parts {
        match p {
            Part::Text(s) => text.push_str(s),
            Part::Date => text.push_str(v.date),
            Part::Time => text.push_str(v.time),
            Part::DateTime => {
                text.push_str(v.date);
                text.push(' ');
                text.push_str(v.time);
            }
            Part::Clipboard => text.push_str(v.clipboard),
            Part::Cursor => {
                cursor_at.get_or_insert(text.len());
            }
        }
    }
    let back = cursor_at.map_or(0, |at| caret_len(&unix_newlines(&text[at..])));
    Rendered {
        text: unix_newlines(&text),
        back,
    }
}

/// Caret steps (arrow presses, Backspaces) to cross `text` (with `\n` line breaks).
/// Editors move by user-perceived character, so "👍🏽" or "e" + combining accent is one step.
pub fn caret_len(text: &str) -> usize {
    text.graphemes(true).count()
}

/// How the text gets into the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Typed character by character; never touches the clipboard.
    Type,
    /// Pasted with Ctrl+V; the clipboard is restored afterwards.
    Paste,
}

/// Multi-line text is pasted: typing a line break presses Enter, which sends the
/// message in chat apps. Long text is pasted because typing it is slow.
pub fn method(text: &str) -> Method {
    if text.contains('\n') || text.chars().count() > TYPE_LIMIT {
        Method::Paste
    } else {
        Method::Type
    }
}

// ---------- typed characters ----------

/// What a typed trigger asks the expander to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Index in the list the buffer was built from.
    pub index: usize,
    /// Characters of the trigger to erase (the whole trigger).
    pub erase: usize,
}

/// The last characters typed in the current field, to spot triggers.
pub struct Typed {
    triggers: Vec<Vec<char>>,
    chars: VecDeque<char>,
    max: usize,
}

impl Typed {
    pub fn new<'a>(triggers: impl IntoIterator<Item = &'a str>) -> Self {
        let triggers: Vec<Vec<char>> = triggers.into_iter().map(|t| t.chars().collect()).collect();
        let max = triggers.iter().map(Vec::len).max().unwrap_or(0);
        Self {
            triggers,
            chars: VecDeque::with_capacity(max + 1),
            max,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.triggers.is_empty()
    }

    /// Adds typed text (one key press). Returns the trigger it completes, preferring
    /// the longest, and then forgets what was typed so the expansion can't trigger
    /// again. Only a trigger that ends with the key press counts: erasing it must
    /// not erase characters typed after it.
    pub fn push(&mut self, text: &str) -> Option<Hit> {
        if self.max == 0 {
            return None;
        }
        for c in text.chars() {
            if c.is_control() {
                self.clear();
                continue;
            }
            self.chars.push_back(c);
            if self.chars.len() > self.max {
                self.chars.pop_front();
            }
        }
        let hit = self.find();
        if hit.is_some() {
            self.clear();
        }
        hit
    }

    fn find(&self) -> Option<Hit> {
        self.triggers
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.is_empty() && t.len() <= self.chars.len())
            .filter(|(_, t)| self.chars.iter().rev().zip(t.iter().rev()).all(|(a, b)| a == b))
            .max_by_key(|(_, t)| t.len())
            .map(|(index, t)| Hit { index, erase: t.len() })
    }

    /// Backspace: the last character is gone.
    pub fn pop(&mut self) {
        self.chars.pop_back();
    }

    /// The caret moved, the window changed or a shortcut was used: start over.
    pub fn clear(&mut self) {
        self.chars.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values<'static> {
        Values {
            date: "06/12/2026",
            time: "14:05",
            clipboard: "copied",
        }
    }

    fn fill(text: &str) -> Rendered {
        render(&parse(text), &values())
    }

    #[test]
    fn old_config_without_snippets_gets_defaults() {
        let c: SnippetsConfig = serde_json::from_str("{}").unwrap();
        assert!(c.enabled);
        assert!(c.snippets.is_empty());
        let s: Snippet = serde_json::from_str(r#"{"id":"a","trigger":":x"}"#).unwrap();
        assert!(s.enabled);
        assert_eq!(s.text, "");
    }

    #[test]
    fn app_names_are_normalized() {
        assert_eq!(normalize_app("  KeePass.EXE "), "keepass.exe");
        assert_eq!(normalize_app(r"C:\Program Files\KeePass\KeePass.exe"), "keepass.exe");
        assert_eq!(normalize_app("   "), "");
        assert_eq!(normalize_app("KeePass"), "keepass.exe");
        assert_eq!(normalize_app("game.bin"), "game.bin");
    }

    #[test]
    fn trigger_rules() {
        assert_eq!(check_trigger(":e", []), Ok(()));
        assert_eq!(check_trigger(":", []), Err(TriggerError::TooShort));
        assert_eq!(check_trigger("", []), Err(TriggerError::TooShort));
        assert_eq!(check_trigger(":a b", []), Err(TriggerError::Whitespace));
        assert_eq!(check_trigger(":a\n", []), Err(TriggerError::Whitespace));
        assert_eq!(check_trigger(&":".repeat(65), []), Err(TriggerError::TooLong));
        assert_eq!(check_trigger(":ção", []), Ok(()));
    }

    #[test]
    fn triggers_that_hide_each_other_are_refused() {
        assert_eq!(
            check_trigger(":email", [":em"]),
            Err(TriggerError::Hides {
                first: ":em".into(),
                second: ":email".into()
            })
        );
        assert_eq!(
            check_trigger(":em", [":email"]),
            Err(TriggerError::Hides {
                first: ":em".into(),
                second: ":email".into()
            })
        );
        // the same ending is fine: the longest wins
        assert_eq!(check_trigger(":myemail", ["email"]), Ok(()));
        assert_eq!(check_trigger(":a", [":a"]), Err(TriggerError::Duplicate(":a".into())));
        assert_eq!(check_trigger(":a", [":b", ""]), Ok(()));
    }

    #[test]
    fn config_check_ignores_the_snippet_itself() {
        let mut c = SnippetsConfig::default();
        let s = Snippet {
            id: "1".into(),
            trigger: ":hi".into(),
            ..Snippet::default()
        };
        c.snippets.push(s.clone());
        assert_eq!(c.check(&s), Ok(()));
        let other = Snippet {
            id: "2".into(),
            ..s.clone()
        };
        assert_eq!(c.check(&other), Err(TriggerError::Duplicate(":hi".into())));
    }

    #[test]
    fn active_skips_disabled_and_invalid() {
        let s = |id: &str, trigger: &str, enabled| Snippet {
            id: id.into(),
            trigger: trigger.into(),
            text: "x".into(),
            enabled,
        };
        let mut c = SnippetsConfig {
            snippets: vec![s("a", ":on", true), s("b", ":off", false), s("c", ":", true)],
            ..SnippetsConfig::default()
        };
        let ids: Vec<_> = c.active().into_iter().map(|s| s.id).collect();
        assert_eq!(ids, ["a"]);
        c.enabled = false;
        assert!(c.active().is_empty());
    }

    #[test]
    fn variables_are_filled() {
        assert_eq!(fill("Hi").text, "Hi");
        assert_eq!(fill("{date} at {time}").text, "06/12/2026 at 14:05");
        assert_eq!(fill("{datetime}").text, "06/12/2026 14:05");
        assert_eq!(fill("> {clipboard}").text, "> copied");
        assert!(uses_clipboard(&parse("a{clipboard}")));
        assert!(!uses_clipboard(&parse("a{date}")));
    }

    #[test]
    fn braces_can_be_written() {
        assert_eq!(fill("{{date}}").text, "{date}");
        assert_eq!(fill("{name} {").text, "{name} {");
        assert_eq!(fill("a } b").text, "a } b");
        assert_eq!(fill("{dat{date}").text, "{dat06/12/2026");
        assert_eq!(fill("ção {time}").text, "ção 14:05");
    }

    #[test]
    fn cursor_counts_characters_after_it() {
        assert_eq!(fill("Dear {cursor},").back, 1);
        assert_eq!(
            fill("<b>{cursor}</b>"),
            Rendered {
                text: "<b></b>".into(),
                back: 4
            }
        );
        assert_eq!(fill("{cursor}açã").back, 3);
        assert_eq!(
            fill("a{cursor}b{cursor}c"),
            Rendered {
                text: "abc".into(),
                back: 2
            }
        );
        assert_eq!(fill("no cursor").back, 0);
        // a Windows line break is one caret step
        assert_eq!(
            fill("{cursor}\r\nx"),
            Rendered {
                text: "\nx".into(),
                back: 2
            }
        );
        assert_eq!(fill("{cursor}{clipboard}").back, 6);
        // one caret step per user-perceived character
        assert_eq!(fill("{cursor} 👍🏽").back, 2);
        assert_eq!(caret_len("ok 👨‍👩‍👧"), 4);
        assert_eq!(caret_len("e\u{301}"), 1);
    }

    #[test]
    fn paste_for_multiline_or_long_text() {
        assert_eq!(method("short"), Method::Type);
        assert_eq!(method("a\nb"), Method::Paste);
        assert_eq!(method(&"x".repeat(TYPE_LIMIT)), Method::Type);
        assert_eq!(method(&"x".repeat(TYPE_LIMIT + 1)), Method::Paste);
    }

    #[test]
    fn typed_trigger_is_found_once() {
        let mut t = Typed::new([":email", ":br"]);
        assert_eq!(t.push(":"), None);
        assert_eq!(t.push("e"), None);
        assert_eq!(t.push("mai"), None);
        assert_eq!(t.push("l"), Some(Hit { index: 0, erase: 6 }));
        // forgotten after a hit
        assert_eq!(t.push("l"), None);
        assert_eq!(t.push("so :br"), Some(Hit { index: 1, erase: 3 }));
        // a trigger followed by more text from the same key press doesn't count
        assert_eq!(t.push(":brx"), None);
    }

    #[test]
    fn longest_matching_trigger_wins() {
        let mut t = Typed::new(["mail", ":mail"]);
        assert_eq!(t.push(":mail"), Some(Hit { index: 1, erase: 5 }));
        assert_eq!(t.push("xmail"), Some(Hit { index: 0, erase: 4 }));
    }

    #[test]
    fn backspace_and_control_keys() {
        let mut t = Typed::new([":ok"]);
        t.push(":ox");
        t.pop();
        assert_eq!(t.push("k"), Some(Hit { index: 0, erase: 3 }));
        t.push(":o");
        t.clear();
        assert_eq!(t.push("k"), None);
        // Enter or Tab arrive as control characters
        assert_eq!(t.push(":o\rk"), None);
    }

    #[test]
    fn accented_and_case_sensitive() {
        let mut t = Typed::new([":ação"]);
        assert_eq!(t.push(":AÇÃO"), None);
        assert_eq!(t.push(":ação"), Some(Hit { index: 0, erase: 5 }));
    }

    #[test]
    fn empty_list_never_matches() {
        let mut t = Typed::new([]);
        assert!(t.is_empty());
        assert_eq!(t.push(":abc"), None);
    }
}
