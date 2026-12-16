//! Element and connector identifiers.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::diag::{Diagnostic, code};

/// A validated identifier: `^[A-Za-z][A-Za-z0-9_-]{0,63}$` (data-model.md Conventions).
///
/// `.`, `@`, `+`, and `%` are reserved as separators in reference strings.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Id(String);

impl JsonSchema for Id {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Id".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "string",
            "pattern": "^[A-Za-z][A-Za-z0-9_-]{0,63}$"
        })
    }
}

impl Id {
    /// Maximum id length in bytes.
    pub const MAX_LEN: usize = 64;

    /// Parses an id, returning an `id.invalid` diagnostic when malformed.
    ///
    /// # Errors
    /// Returns the diagnostic describing why `s` is not a valid id.
    pub fn parse(s: &str) -> Result<Self, Diagnostic> {
        let bad = |why: String, hint: String| {
            Diagnostic::error(code::ID_INVALID, format!("Invalid id '{s}': {why}.")).with_hint(hint)
        };
        let mut chars = s.chars();
        let Some(first) = chars.next() else {
            return Err(bad(
                "an id cannot be empty".into(),
                "Use letters, digits, '_' or '-', starting with a letter.".into(),
            ));
        };
        if s.len() > Self::MAX_LEN {
            return Err(bad(
                format!("longer than {} characters", Self::MAX_LEN),
                "Shorten the id.".into(),
            ));
        }
        if let Some(c) = s.chars().find(|c| matches!(c, '.' | '@' | '+' | '%')) {
            return Err(bad(
                format!("'{c}' is reserved as a separator in references"),
                format!("Replace '{c}' with '-' or '_'."),
            ));
        }
        if !first.is_ascii_alphabetic() {
            return Err(bad(
                "must start with a letter".into(),
                "Start the id with A-Z or a-z.".into(),
            ));
        }
        if let Some(c) = chars.find(|c| !(c.is_ascii_alphanumeric() || *c == '_' || *c == '-')) {
            return Err(bad(
                format!("'{c}' is not allowed"),
                "Use only letters, digits, '_' and '-'.".into(),
            ));
        }
        Ok(Self(s.to_string()))
    }

    /// The id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.0
    }
}

impl TryFrom<String> for Id {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::parse(&s).map_err(|d| d.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_ids() {
        for ok in ["a", "web", "Web_1", "a-b", "x9", &"a".repeat(64)] {
            assert!(Id::parse(ok).is_ok(), "{ok}");
        }
    }

    #[test]
    fn rejects_invalid_ids() {
        for bad in [
            "",
            "1a",
            "-a",
            "_a",
            "a.b",
            "a@1",
            "a+b",
            "a%",
            "a b",
            "é",
            &"a".repeat(65),
        ] {
            let e = Id::parse(bad).expect_err(bad);
            assert_eq!(e.code, "id.invalid", "{bad}");
        }
    }

    #[test]
    fn reserved_separator_hint_names_character() {
        let e = Id::parse("a.b").expect_err("reserved");
        assert!(e.hint.as_deref().is_some_and(|h| h.contains('.')));
    }

    #[test]
    fn orders_bytewise() {
        let mut v = [
            Id::parse("b").unwrap(),
            Id::parse("B").unwrap(),
            Id::parse("a").unwrap(),
        ];
        v.sort();
        let s: Vec<_> = v.iter().map(Id::as_str).collect();
        assert_eq!(s, ["B", "a", "b"]);
    }
}
