//! The diagram root and header.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Serialize, Serializer};

use crate::model::connector::Connector;
use crate::model::element::Element;
use crate::model::id::Id;
use crate::model::theme::{Rule, Scalar};
use crate::value::Num;

/// The format version this build reads and writes (major, minor).
pub const FORMAT_VERSION: (u32, u32) = (0, 1);

/// Canvas size: content bounds plus the canvas margin, or a fixed width and height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasSize {
    /// Derived from the content (default).
    Auto,
    /// A fixed width and height.
    Fixed(Num, Num),
}

impl Serialize for CanvasSize {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => s.serialize_str("auto"),
            Self::Fixed(w, h) => [w, h].serialize(s),
        }
    }
}

impl JsonSchema for CanvasSize {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "CanvasSize".into()
    }

    fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let n = g.subschema_for::<Num>();
        schemars::json_schema!({
            "description": "auto, or [width, height] with lengths of at least 0.",
            "oneOf": [
                { "const": "auto" },
                { "type": "array", "items": n, "minItems": 2, "maxItems": 2 }
            ]
        })
    }
}

/// Canvas settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Canvas {
    /// Canvas size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<CanvasSize>,
    /// Background colour, or `transparent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
}

/// A whole diagram document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Diagram {
    /// Format version, `"MAJOR.MINOR"`.
    pub boxscape: String,
    /// Title; a warning is raised when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Accessible description of the whole diagram.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Absolute http(s) URL of the source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Ordered theme `extends` list (later overrides earlier).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub theme: Vec<String>,
    /// Diagram-level token overrides.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub tokens: BTreeMap<String, Scalar>,
    /// Diagram-level stylesheet (cascade layer 2), in source order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<Rule>,
    /// Canvas settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Canvas>,
    /// Root-space elements, keyed by id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub elements: BTreeMap<Id, Element>,
    /// Connectors, keyed by id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub connectors: BTreeMap<Id, Connector>,
}

impl Diagram {
    /// An empty diagram at the current format version.
    #[must_use]
    pub fn new() -> Self {
        Self {
            boxscape: format!("{}.{}", FORMAT_VERSION.0, FORMAT_VERSION.1),
            title: None,
            description: None,
            source: None,
            theme: Vec::new(),
            tokens: BTreeMap::new(),
            styles: Vec::new(),
            canvas: None,
            elements: BTreeMap::new(),
            connectors: BTreeMap::new(),
        }
    }
}

impl Default for Diagram {
    fn default() -> Self {
        Self::new()
    }
}
