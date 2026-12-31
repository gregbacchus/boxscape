//! Elements: the common properties plus the `box`, `text`, and `container` types.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::model::container::Container;
use crate::model::id::Id;
use crate::model::table::{Entity, Table};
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
    /// Cylinder (database), caps on top and bottom.
    Cylinder,
    /// Cylinder lying on its side, caps left and right (queue, pipe).
    #[serde(rename = "cylinder-horizontal")]
    CylinderHorizontal,
}

impl Shape {
    /// All shapes, in documentation order.
    pub const ALL: [Self; 6] = [
        Self::Rectangle,
        Self::Rounded,
        Self::Ellipse,
        Self::Diamond,
        Self::Cylinder,
        Self::CylinderHorizontal,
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
            Self::CylinderHorizontal => "cylinder-horizontal",
        }
    }
}

/// A position inside or on the outline of a box: the nine anchor names, in reading order.
///
/// The key of a text zone or a badge (feature 006). The derived ordering is the reading order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    /// Top-left corner.
    TopLeft,
    /// Top side.
    Top,
    /// Top-right corner.
    TopRight,
    /// Left side.
    Left,
    /// Center.
    Center,
    /// Right side.
    Right,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom side.
    Bottom,
    /// Bottom-right corner.
    BottomRight,
}

impl Position {
    /// All nine positions in reading order.
    pub const ALL: [Self; 9] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Left,
        Self::Center,
        Self::Right,
        Self::BottomLeft,
        Self::Bottom,
        Self::BottomRight,
    ];

    /// The file-format name (also the anchor name).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::Top => "top",
            Self::TopRight => "top-right",
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::BottomLeft => "bottom-left",
            Self::Bottom => "bottom",
            Self::BottomRight => "bottom-right",
        }
    }
}

impl Shape {
    /// The positions a badge may take on this shape: points on the drawn outline (FR-007).
    #[must_use]
    pub const fn badge_positions(self) -> &'static [Position] {
        match self {
            Self::Rectangle | Self::Rounded => &[
                Position::TopLeft,
                Position::Top,
                Position::TopRight,
                Position::Left,
                Position::Right,
                Position::BottomLeft,
                Position::Bottom,
                Position::BottomRight,
            ],
            Self::Ellipse | Self::Diamond | Self::Cylinder | Self::CylinderHorizontal => &[
                Position::Top,
                Position::Left,
                Position::Right,
                Position::Bottom,
            ],
        }
    }

    /// The positions a text zone may take on this shape (FR-003).
    #[must_use]
    pub const fn text_positions(self) -> &'static [Position] {
        match self {
            Self::Ellipse | Self::Diamond => &[Position::Center],
            _ => &Position::ALL,
        }
    }
}

/// One text zone or badge: its text, and an optional class list and style of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    /// The text.
    pub text: String,
    /// Classes selecting theme rules for this part.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Inline style for this part only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

impl Part {
    /// A part with only text.
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            class: Vec::new(),
            style: None,
        }
    }

    /// True when the part has neither class nor style.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.class.is_empty() && self.style.is_none()
    }
}

/// A non-empty map from position to part, ordered by position (reading order).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartMap(pub BTreeMap<Position, Part>);

impl PartMap {
    /// The map with one plain part at `at`.
    #[must_use]
    pub fn single(at: Position, text: impl Into<String>) -> Self {
        Self(BTreeMap::from([(at, Part::plain(text))]))
    }

    /// The plain text, when the map is exactly one plain part at `at`.
    #[must_use]
    pub fn only_plain(&self, at: Position) -> Option<&str> {
        let mut it = self.0.iter();
        match (it.next(), it.next()) {
            (Some((p, part)), None) if *p == at && part.is_plain() => Some(&part.text),
            _ => None,
        }
    }
}

/// The schema of a `text` or `badge` value: a string, or a map from position to a string or a part.
#[derive(JsonSchema)]
#[allow(dead_code)]
#[serde(untagged)]
enum PartsSchema {
    Text(String),
    Map(BTreeMap<Position, PartSchema>),
}

#[derive(JsonSchema)]
#[allow(dead_code)]
#[serde(untagged)]
enum PartSchema {
    Text(String),
    Full(PartFullSchema),
}

#[derive(JsonSchema)]
#[allow(dead_code)]
struct PartFullSchema {
    text: String,
    class: Option<Vec<String>>,
    style: Option<Style>,
}

/// Which point of an element is placed at its `at` position, on one axis (feature 005).
///
/// `start` is left (x) or top (y), `end` is right or bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Place {
    /// Left or top edge.
    Start,
    /// The middle (the default).
    Center,
    /// Right or bottom edge.
    End,
}

impl Place {
    /// All values, in documentation order.
    pub const ALL: [Self; 3] = [Self::Start, Self::Center, Self::End];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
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
#[allow(clippy::large_enum_variant)] // containers hold their ordered children inline; boxes are rare to copy
pub enum Body {
    /// A shape with optional text.
    Box {
        /// The outline shape.
        #[serde(default, skip_serializing_if = "is_default_shape")]
        shape: Shape,
        /// Text content: one text at `center`, or texts at several positions.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[schemars(with = "Option<PartsSchema>")]
        text: Option<PartMap>,
        /// Badges: decorations centered on outline points of the box.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[schemars(with = "Option<PartsSchema>")]
        badge: Option<PartMap>,
        /// A `library:name` icon drawn before the text.
        #[serde(skip_serializing_if = "Option::is_none")]
        icon: Option<String>,
    },
    /// Free text with no outline.
    Text {
        /// Text content.
        text: String,
    },
    /// A named icon from a library, with an optional caption below it.
    Icon {
        /// `library:name`.
        icon: String,
        /// The caption.
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Custom SVG art with named anchors.
    Svg(crate::model::svg::Svg),
    /// An interaction over time.
    Sequence(crate::model::sequence::Sequence),
    /// A container with slots and children.
    Container(Container),
    /// A table of columns and rows.
    Table(Table),
    /// An entity of an entity-relationship diagram.
    Entity(Entity),
}

impl Body {
    /// Every icon this element names, with the property path of each below the element.
    #[must_use]
    pub fn icons(&self) -> Vec<(String, &str)> {
        match self {
            Body::Sequence(s) => s
                .participants
                .iter()
                .filter_map(|(id, p)| Some((format!("participants.{id}.icon"), p.icon.as_deref()?)))
                .collect(),
            _ => self
                .icon()
                .map(|i| ("icon".to_string(), i))
                .into_iter()
                .collect(),
        }
    }

    /// The icon this element names, whatever its type.
    #[must_use]
    pub fn icon(&self) -> Option<&str> {
        match self {
            Body::Icon { icon, .. } => Some(icon),
            Body::Box { icon, .. } => icon.as_deref(),
            Body::Container(c) => c.icon.as_deref(),
            Body::Table(t) => t.icon.as_deref(),
            Body::Entity(e) => e.icon.as_deref(),
            Body::Text { .. } | Body::Svg(_) | Body::Sequence(_) => None,
        }
    }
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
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
    /// The point of the element placed at `at`: horizontal then vertical (default `[center, center]`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<[Place; 2]>,
    /// Width and height.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[Value; 2]>,
    /// Minimum width and height.
    #[serde(rename = "min-size", skip_serializing_if = "Option::is_none")]
    pub min_size: Option<[Value; 2]>,
    /// Maximum width and height.
    #[serde(rename = "max-size", skip_serializing_if = "Option::is_none")]
    pub max_size: Option<[Value; 2]>,
    /// Author-set maximum width for text; makes wrapping happen (box and text elements only).
    #[serde(rename = "max-width", skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Length>,
    /// Outer margin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub margin: Option<Edges>,
    /// Flow order within an auto-layout parent (default 0).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub order: i64,
    /// Paint order within the parent (default 0).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub z: i64,
    /// Free-form metadata; never affects rendering.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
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
            anchor: None,
            size: None,
            min_size: None,
            max_size: None,
            max_width: None,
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
            Body::Icon { .. } => "icon",
            Body::Svg(_) => "svg",
            Body::Sequence(_) => "sequence",
            Body::Container(_) => "container",
            Body::Table(_) => "table",
            Body::Entity(_) => "entity",
        }
    }
}

/// One element found by [`Element::walk`]: where it is and who its parent is.
#[derive(Debug, Clone)]
pub struct Found<'a> {
    /// The element's id; `None` for an anonymous slot element.
    pub id: Option<&'a Id>,
    /// The element.
    pub element: &'a Element,
    /// The property path of the element in the document, for example `elements.c.children.b`.
    pub path: String,
    /// Containers from the outermost to the direct parent.
    pub ancestors: Vec<&'a Element>,
}

impl Element {
    /// The container data, when this is a container.
    #[must_use]
    pub const fn container(&self) -> Option<&Container> {
        match &self.body {
            Body::Container(c) => Some(c),
            _ => None,
        }
    }

    /// Visits this element and everything below it, parents before children; children in id order,
    /// slot content in slot-name order before children.
    pub fn walk<'a>(
        &'a self,
        id: Option<&'a Id>,
        path: &str,
        ancestors: &mut Vec<&'a Self>,
        out: &mut Vec<Found<'a>>,
    ) {
        out.push(Found {
            id,
            element: self,
            path: path.to_string(),
            ancestors: ancestors.clone(),
        });
        if let Some(c) = self.container() {
            ancestors.push(self);
            for (name, slot) in &c.slots {
                if let crate::model::container::Slot::Element(e) = slot {
                    e.walk(None, &format!("{path}.slots.{name}"), ancestors, out);
                }
            }
            for (cid, child) in &c.children {
                child.walk(Some(cid), &format!("{path}.children.{cid}"), ancestors, out);
            }
            ancestors.pop();
        }
    }
}
