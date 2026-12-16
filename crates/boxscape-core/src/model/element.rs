//! Elements: the common properties plus the `box` and `text` types.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::model::theme::{Scalar, Style};
use crate::value::{Length, Value};

/// The built-in box shapes (FR-008a).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// Plain rectangle (default).
    #[default]
    Rectangle,
    /// Rectangle with rounded corners.
    Rounded,
    /// Ellipse.
    Ellipse,
    /// Diamond.
    Diamond,
    /// Cylinder (database).
    Cylinder,
}

impl Shape {
    /// All shapes, in documentation order.
    pub const ALL: [Self; 5] = [
        Self::Rectangle,
        Self::Rounded,
        Self::Ellipse,
        Self::Diamond,
        Self::Cylinder,
    ];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rectangle => "rectangle",
            Self::Rounded => "rounded",
            Self::Ellipse => "ellipse",
            Self::Diamond => "diamond",
            Self::Cylinder => "cylinder",
        }
    }
}

/// Margin: one length for all sides, or `[top, right, bottom, left]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Edges {
    /// The same on all four sides.
    All(Length),
    /// Top, right, bottom, left.
    Each([Length; 4]),
}

/// Properties of the element types this feature ships, selected by `type`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Body {
    /// A shape with optional text.
    Box {
        /// The outline shape.
        #[serde(skip_serializing_if = "is_default_shape")]
        shape: Shape,
        /// Text content.
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Free text with no outline.
    Text {
        /// Text content.
        text: String,
    },
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_default_shape(s: &Shape) -> bool {
    *s == Shape::Rectangle
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(n: &i64) -> bool {
    *n == 0
}

/// A diagram element.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Element {
    /// The type and its own properties.
    #[serde(flatten)]
    pub body: Body,
    /// Style classes, sorted and de-duplicated in canonical form.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Human-readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Accessible description; never affects geometry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Position in the parent content box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[Value; 2]>,
    /// Width and height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[Value; 2]>,
    /// Minimum width and height.
    #[serde(rename = "min-size", skip_serializing_if = "Option::is_none")]
    pub min_size: Option<[Value; 2]>,
    /// Maximum width and height.
    #[serde(rename = "max-size", skip_serializing_if = "Option::is_none")]
    pub max_size: Option<[Value; 2]>,
    /// Outer margin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<Edges>,
    /// Flow order within an auto-layout parent (default 0).
    #[serde(skip_serializing_if = "is_zero")]
    pub order: i64,
    /// Paint order within the parent (default 0).
    #[serde(skip_serializing_if = "is_zero")]
    pub z: i64,
    /// Free-form metadata; never affects rendering.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, Scalar>,
    /// Inline style overrides (cascade layer 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

impl Element {
    /// A box with default shape and no text.
    #[must_use]
    pub fn new(body: Body) -> Self {
        Self {
            body,
            class: Vec::new(),
            name: None,
            description: None,
            at: None,
            size: None,
            min_size: None,
            max_size: None,
            margin: None,
            order: 0,
            z: 0,
            meta: BTreeMap::new(),
            style: None,
        }
    }

    /// The `type` name used in the file.
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self.body {
            Body::Box { .. } => "box",
            Body::Text { .. } => "text",
        }
    }
}
