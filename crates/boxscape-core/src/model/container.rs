//! Containers: kinds, layout data, slots, scoped styles, and children (data and validity only; FR-012 to FR-016).

use indexmap::IndexMap;
use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::model::element::{Edges, Element};
use crate::model::id::Id;
use crate::model::theme::Rule;
use crate::value::Length;

/// The built-in container kinds (FR-015a).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ContainerKind {
    /// A plain group with a title.
    #[default]
    Group,
    /// A card with header and footer.
    Card,
    /// A panel with title and subtitle.
    Panel,
    /// A swimlane with a side header.
    Lane,
}

impl ContainerKind {
    /// All kinds, in documentation order.
    pub const ALL: [Self; 4] = [Self::Group, Self::Card, Self::Panel, Self::Lane];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::Card => "card",
            Self::Panel => "panel",
            Self::Lane => "lane",
        }
    }

    /// The slots a document may fill for this kind (the body is `children`).
    #[must_use]
    pub const fn slots(self) -> &'static [&'static str] {
        match self {
            Self::Group => &["title"],
            Self::Card => &["header", "footer"],
            Self::Panel => &["title", "subtitle"],
            Self::Lane => &["header"],
        }
    }
}

/// The layout mode of a container's children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    /// Children are placed only by `at`.
    None,
    /// A row or a column.
    Stack,
    /// Wraps on overflow.
    Flow,
    /// A grid with a fixed number of columns.
    Grid,
}

impl LayoutMode {
    /// All modes.
    pub const ALL: [Self; 4] = [Self::None, Self::Stack, Self::Flow, Self::Grid];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Stack => "stack",
            Self::Flow => "flow",
            Self::Grid => "grid",
        }
    }
}

/// The main axis of a stack or flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Left to right.
    Row,
    /// Top to bottom.
    Column,
}

/// Cross-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    /// At the start.
    Start,
    /// Centered.
    Center,
    /// At the end.
    End,
    /// Stretched to fill.
    Stretch,
}

/// Main-axis distribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub enum Justify {
    /// At the start.
    #[serde(rename = "start")]
    Start,
    /// Centered.
    #[serde(rename = "center")]
    Center,
    /// At the end.
    #[serde(rename = "end")]
    End,
    /// Spread with equal space between.
    #[serde(rename = "space-between")]
    SpaceBetween,
}

/// How a container lays out its children.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Layout {
    /// The layout mode.
    pub mode: LayoutMode,
    /// Main axis (`stack` and `flow`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
    /// Space between children.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<Length>,
    /// Cross-axis alignment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    /// Main-axis distribution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub justify: Option<Justify>,
    /// Number of columns (`grid`, at least 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<i64>,
    /// Whether a stack wraps on overflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

impl Layout {
    /// A layout with only a mode.
    #[must_use]
    pub const fn new(mode: LayoutMode) -> Self {
        Self {
            mode,
            direction: None,
            gap: None,
            align: None,
            justify: None,
            columns: None,
            wrap: None,
        }
    }
}

/// The content of one slot: plain text (shorthand for a text element) or an anonymous element.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Slot {
    /// Text shorthand.
    Text(String),
    /// A full element. Slot elements have no id; address the slot itself (`card.header`).
    Element(Box<Element>),
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(b: &bool) -> bool {
    !*b
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_group(k: &ContainerKind) -> bool {
    *k == ContainerKind::Group
}

/// The extra properties of `type: container`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Container {
    /// Selects the slot set (default `group`).
    #[serde(default, skip_serializing_if = "is_group")]
    pub kind: ContainerKind,
    /// How children are laid out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    /// Inner padding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<Edges>,
    /// Whether overflow is hidden (default false).
    #[serde(default, skip_serializing_if = "is_false")]
    pub clip: bool,
    /// Layer 3 stylesheet, scoped to this container's subtree.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<Rule>,
    /// Slot content by slot name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, Slot>,
    /// The body content.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub children: IndexMap<Id, Element>,
    /// A `library:name` icon drawn before the title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

impl Direction {
    /// All directions.
    pub const ALL: [Self; 2] = [Self::Row, Self::Column];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
        }
    }
}

impl Align {
    /// All alignments.
    pub const ALL: [Self; 4] = [Self::Start, Self::Center, Self::End, Self::Stretch];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Stretch => "stretch",
        }
    }
}

impl Justify {
    /// All distributions.
    pub const ALL: [Self; 4] = [Self::Start, Self::Center, Self::End, Self::SpaceBetween];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::SpaceBetween => "space-between",
        }
    }
}
