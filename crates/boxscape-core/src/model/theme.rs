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
    /// A list of scalars (for example `padding: [8, 12, 8, 12]`).
    List(Vec<Scalar>),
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

/// Layout properties for one container slot (placement, size, align, padding, gap, direction).
pub type SlotLayout = Style;

/// A theme document (data-model.md `Theme`): tokens, rules, and container slot layouts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ThemeDoc {
    /// The theme's name.
    pub theme: String,
    /// Theme revision (informational).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// Themes this one extends, applied left to right before its own content.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extends: Vec<String>,
    /// Token definitions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tokens: BTreeMap<String, Scalar>,
    /// Style rules, in source order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    /// Container kind → slot name → slot layout.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub containers: BTreeMap<String, BTreeMap<String, SlotLayout>>,
}
