//! UI language setting, shared by the backend texts and the interface.

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
pub enum Language {
    /// Used on first run, and for files saved before the setting existed.
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::En, Language::PtBr];

    /// The language code saved in the config and used by the UI.
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::PtBr => "pt-BR",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code() == code)
    }
}

/// An unknown value (a newer version's language, a hand-edited file) falls back to the
/// default instead of failing, so the rest of the config is never lost because of it.
impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = serde_json::Value::deserialize(d)?;
        Ok(v.as_str().and_then(Language::from_code).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_roundtrip() {
        for l in Language::ALL {
            let json = serde_json::to_string(&l).unwrap();
            assert_eq!(json, format!("\"{}\"", l.code()));
            assert_eq!(serde_json::from_str::<Language>(&json).unwrap(), l);
        }
    }

    #[test]
    fn unknown_or_wrong_type_gives_default() {
        for json in [r#""fr""#, r#""pt""#, "3", "null"] {
            assert_eq!(serde_json::from_str::<Language>(json).unwrap(), Language::En, "{json}");
        }
    }
}
