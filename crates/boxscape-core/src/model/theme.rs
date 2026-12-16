//! Style value types shared by diagram stylesheets, themes, and inline element styles.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::value::Num;

/// A free-form scalar: text, a number, or a boolean (token values, style values, metadata).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Scalar {
    /// Text (colours, tokens such as `$space-2`, names).
    Text(String),
    /// A number.
    Number(Num),
    /// A boolean.
    Bool(bool),
}

/// A flat map of style properties (`fill`, `font.size`, ...), sorted by name in canonical form.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct Style(pub BTreeMap<String, Scalar>);

/// One stylesheet rule: a selector and the properties it sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Rule {
    /// The selector (contracts/theme-rules.md).
    pub select: String,
    /// The properties set.
    pub set: Style,
}
