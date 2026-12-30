//! Annotations (feature 009): callouts, numbered markers and the legend.

use schemars::JsonSchema;
use serde::Serialize;

use crate::model::connector::ser_ref;
use crate::model::theme::Style;
use crate::value::{Ref, Value};

/// What a callout's lead-line points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum CalloutTarget {
    /// A point `[x, y]` in diagram space.
    Point([Value; 2]),
    /// An element, anchor, row or cell (`api.top`, `orders.rows.id`), or a fraction along a
    /// connector (`query@0.25`; the midpoint without `@`).
    Ref(
        #[serde(serialize_with = "ser_ref")]
        #[schemars(with = "String")]
        Ref,
    ),
}

/// A callout; without a target it is a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Callout {
    /// The text.
    pub text: String,
    /// The number or short label that ties this note to a marker. With a legend, the note is listed
    /// there instead of being drawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<String>,
    /// Classes, for styling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Accessible description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What the lead-line points at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<CalloutTarget>,
    /// The center of the box; absent places it automatically beside the target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[Value; 2]>,
    /// Inline style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// A badge on a target, repeating the label of a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NoteMarker {
    /// The label of the note this points to.
    pub label: String,
    /// Classes, for styling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Accessible description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Where the badge sits.
    pub target: CalloutTarget,
    /// Inline style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// The list of numbered notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Legend {
    /// The heading.
    pub title: String,
    /// The center; absent places it below the diagram, on the left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[Value; 2]>,
    /// Classes, for styling.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Inline style.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}
