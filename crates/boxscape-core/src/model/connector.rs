//! Connectors: links between two attachments (data and validity only; geometry is feature 002).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Serialize, Serializer};

use crate::model::theme::{Scalar, Style};
use crate::value::{Length, Num, Ref};

/// Where a label sits along the connector.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LabelPos {
    /// At the start.
    Start,
    /// At the middle (default).
    #[default]
    Mid,
    /// At the end.
    End,
    /// A fraction of the path length, `0..1` (thousandths).
    Fraction(Num),
}

impl LabelPos {
    /// The position as thousandths of the path (0 to 1000), for ordering.
    #[must_use]
    pub const fn thousandths(self) -> i64 {
        match self {
            Self::Start => 0,
            Self::Mid => 500,
            Self::End => 1000,
            Self::Fraction(n) => n.thousandths(),
        }
    }

    /// The file-format text.
    #[must_use]
    pub fn text(self) -> String {
        match self {
            Self::Start => "start".into(),
            Self::Mid => "mid".into(),
            Self::End => "end".into(),
            Self::Fraction(n) => n.to_string(),
        }
    }
}

impl Serialize for LabelPos {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.text())
    }
}

impl JsonSchema for LabelPos {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "LabelPos".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "start, mid, end, or a quoted fraction of the path length between 0 and 1.",
            "type": "string",
            "pattern": "^(start|mid|end|0|1|0\\.[0-9]{1,3})$"
        })
    }
}

/// Horizontal alignment of label text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum LabelAlign {
    /// Start-aligned.
    Start,
    /// Centred (default).
    #[default]
    Centre,
    /// End-aligned.
    End,
}

impl LabelAlign {
    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Centre => "centre",
            Self::End => "end",
        }
    }
}

/// A text label on a connector (FR-030).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Label {
    /// The text.
    pub text: String,
    /// Position along the path (default `mid`).
    #[serde(skip_serializing_if = "is_mid")]
    pub at: LabelPos,
    /// Displacement `[dx, dy]` of the label anchor point, in the connector's space.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<[Length; 2]>,
    /// Text alignment (default `centre`).
    #[serde(skip_serializing_if = "is_centre")]
    pub align: LabelAlign,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_mid(p: &LabelPos) -> bool {
    *p == LabelPos::Mid
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_centre(a: &LabelAlign) -> bool {
    *a == LabelAlign::Centre
}

/// A connector between two attachments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Connector {
    /// Start attachment, `id[.target-path][.anchor][@fraction]`.
    #[serde(serialize_with = "ser_ref")]
    #[schemars(with = "String")]
    pub from: Ref,
    /// End attachment.
    #[serde(serialize_with = "ser_ref")]
    #[schemars(with = "String")]
    pub to: Ref,
    /// Style classes, sorted and de-duplicated in canonical form.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Human-readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Accessible description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Text labels, sorted by (`at`, `text`) in canonical form.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<Label>,
    /// Free-form metadata.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, Scalar>,
    /// Inline style overrides (cascade layer 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

fn ser_ref<S: Serializer>(r: &Ref, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&r.to_string())
}

impl Connector {
    /// A connector with no labels or styling.
    #[must_use]
    pub fn new(from: Ref, to: Ref) -> Self {
        Self {
            from,
            to,
            class: Vec::new(),
            name: None,
            description: None,
            labels: Vec::new(),
            meta: BTreeMap::new(),
            style: None,
        }
    }
}
