//! The resolved-geometry result (specs/002-geometry-resolution/data-model.md).
//!
//! Every length is a [`Num`]. Maps are `BTreeMap`s keyed by id, so output order is byte order.
//! Nothing here is stored in a diagram file (FR-016a).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Serialize;

use crate::diag::Diagnostic;
pub use crate::model::connector::Side;
use crate::value::Num;

/// The version of the result format.
pub const SCHEMA_VERSION: &str = "1";

fn schema_version() -> &'static str {
    SCHEMA_VERSION
}

/// The outcome of resolution: geometry on success, or the complete list of errors (all or nothing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Resolution {
    /// Result format version, `"1"`.
    #[serde(default = "schema_version")]
    pub schema_version: &'static str,
    /// The geometry; absent when resolution failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub geometry: Option<ResolvedGeometry>,
    /// Warnings on success; every error on failure.
    pub diagnostics: Vec<Diagnostic>,
}

impl Resolution {
    /// A successful result with its warnings.
    #[must_use]
    pub const fn succeeded(geometry: ResolvedGeometry, diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            geometry: Some(geometry),
            diagnostics,
        }
    }

    /// A failed result: diagnostics only.
    #[must_use]
    pub const fn failed(diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            geometry: None,
            diagnostics,
        }
    }

    /// True when geometry is present.
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        self.geometry.is_some()
    }
}

/// An axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Rect {
    /// Left edge.
    pub x: Num,
    /// Top edge.
    pub y: Num,
    /// Width.
    pub w: Num,
    /// Height.
    pub h: Num,
}

/// A point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Point {
    /// Horizontal position.
    pub x: Num,
    /// Vertical position.
    pub y: Num,
}

/// The resolved diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ResolvedGeometry {
    /// The canvas rectangle.
    pub canvas: Rect,
    /// Every element, by id.
    pub elements: BTreeMap<String, ElementGeometry>,
    /// Every connector, by id.
    pub connectors: BTreeMap<String, ConnectorGeometry>,
    /// Callouts by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub callouts: BTreeMap<String, CalloutGeometry>,
    /// Numbered badges, by marker id, or by callout id for a badge at a note's own target.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub markers: BTreeMap<String, MarkerBadge>,
    /// The legend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legend: Option<LegendGeometry>,
}

impl ResolvedGeometry {
    /// A geometry with a canvas and nothing else.
    #[must_use]
    pub const fn empty(canvas: Rect) -> Self {
        Self {
            canvas,
            elements: BTreeMap::new(),
            connectors: BTreeMap::new(),
            callouts: BTreeMap::new(),
            markers: BTreeMap::new(),
            legend: None,
        }
    }
}

/// One element's resolved geometry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ElementGeometry {
    /// Position in the parent's content box, and size.
    pub r#box: Rect,
    /// Position in diagram space.
    pub abs: Rect,
    /// Content box (inside padding and reserved slots).
    pub content: Rect,
    /// Non-empty or reserved slots, by name.
    pub slots: BTreeMap<String, SlotGeometry>,
    /// Label or text content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
    /// Every text of a box whose `text` is not a plain string, by position, `center` included
    /// (feature 006). `text` keeps the center text.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub texts: BTreeMap<String, TextBox>,
    /// True when `clip` is set.
    pub clipped: bool,
    /// Published anchors, by name.
    pub anchors: BTreeMap<String, Point>,
    /// For containers: the local origin, in diagram space. Children's `at` coordinates are measured from
    /// it; it differs from the content box's corner when the container pans (a `fit` axis).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<Point>,
    /// Rows and cells of a table or entity (feature 008).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<TableGeometry>,
    /// Where the icon of an `icon` element is drawn (feature 010).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconGeometry>,
    /// Parts of a sequence diagram (feature 011).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<SequenceGeometry>,
    /// Badges by position, only when the box has any (feature 006).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub badges: BTreeMap<String, BadgeGeometry>,
}

/// A sequence diagram, in diagram space.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceGeometry {
    /// Participants, left to right.
    pub participants: Vec<SequenceParticipant>,
    /// Bands behind grouped participants.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<SequenceBox>,
    /// Activation bars, outer before inner.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub activations: Vec<SequenceBox>,
    /// Frames, outer before inner.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fragments: Vec<SequenceFragment>,
    /// Messages in time order.
    pub messages: Vec<SequenceMessage>,
    /// Notes and references, in time order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<SequenceBox>,
    /// Dividers and delays, in time order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<SequenceRule>,
}

/// A participant: its head and lifeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceParticipant {
    /// Its id.
    pub id: String,
    /// `service`, `actor`, `database`, `queue` or `boundary`.
    pub kind: String,
    /// The head.
    pub r#box: Rect,
    /// The name.
    pub text: TextBox,
    /// The icon above the name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconGeometry>,
    /// Where a person is drawn, for an actor without an icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure: Option<Rect>,
    /// Top and bottom of the lifeline.
    pub lifeline: [Point; 2],
    #[serde(skip)]
    pub(crate) paint: usize,
}

/// A rectangle with optional text: a group band, activation, note or reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceBox {
    /// The rectangle.
    pub r#box: Rect,
    /// Its words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
    /// The `ref` corner label of a reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab: Option<SequenceTab>,
    #[serde(skip)]
    pub(crate) paint: usize,
}

/// The labeled corner of a frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceTab {
    /// The corner box.
    pub r#box: Rect,
    /// The operator.
    pub text: TextBox,
}

/// A frame around steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceFragment {
    /// The frame.
    pub r#box: Rect,
    /// The operator in its corner.
    pub tab: SequenceTab,
    /// Guards, the first beside the corner and one under each separator.
    pub guards: Vec<TextBox>,
    /// The tops of the further branches.
    pub separators: Vec<Num>,
    #[serde(skip)]
    pub(crate) paint: usize,
}

/// One message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceMessage {
    /// The line, from sender to receiver; four points for a message to itself.
    pub points: Vec<Point>,
    /// `sync`, `async`, `reply` or `stream`.
    pub kind: String,
    /// The label, with its number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
    /// The cross where the receiver ends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destroy: Option<Point>,
    /// It comes from outside the diagram.
    pub found: bool,
    /// It goes outside the diagram.
    pub lost: bool,
    #[serde(skip)]
    pub(crate) paint: usize,
}

/// A divider or a delay across the diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SequenceRule {
    /// The band.
    pub r#box: Rect,
    /// Its words.
    pub text: TextBox,
    /// A delay rather than a section divider.
    pub delay: bool,
    #[serde(skip)]
    pub(crate) paint: usize,
}

/// A placed icon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct IconGeometry {
    /// `library:name`.
    pub name: String,
    /// The square it is drawn in, in diagram space.
    pub r#box: Rect,
}

/// A badge: the pill rectangle (diagram space) and its text block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct BadgeGeometry {
    /// The pill rectangle in diagram space.
    pub r#box: Rect,
    /// The badge text block.
    pub text: TextBox,
}

/// The rows of a table or entity, in diagram space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TableGeometry {
    /// The title row, spanning the table.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<CellGeometry>,
    /// The column header row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<RowGeometry>,
    /// Body rows by row id (entity: column name).
    pub rows: BTreeMap<String, RowGeometry>,
}

/// One table row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RowGeometry {
    /// The row rectangle.
    pub r#box: Rect,
    /// Cells by column id (entity: `key`, `name`, `type`).
    pub cells: BTreeMap<String, CellGeometry>,
}

/// One table cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CellGeometry {
    /// The cell rectangle.
    pub r#box: Rect,
    /// The cell text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
    /// The cell badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<BadgeGeometry>,
}

/// A reserved or filled container slot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SlotGeometry {
    /// The band rectangle in diagram space.
    pub r#box: Rect,
    /// The slot content's text block, when it has text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<TextBox>,
    /// The icon before the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconGeometry>,
}

/// One laid-out line of text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TextLine {
    /// The line's text.
    pub text: String,
    /// Left edge of the line.
    pub x: Num,
    /// Top edge of the line.
    pub y: Num,
    /// Measured width.
    pub width: Num,
}

/// Measured and wrapped text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct TextBox {
    /// Top-left corner of the block in diagram space.
    pub at: Point,
    /// Lines in order, offsets inside the block.
    pub lines: Vec<TextLine>,
    /// Widest line.
    pub width: Num,
    /// Total height.
    pub height: Num,
    /// Resolved reference family: `sans` or `mono`.
    pub font: String,
    /// True when the requested family was mapped to a reference family.
    pub substituted: bool,
    /// Degrees the block is turned counterclockwise, `270` for vertical slot text (omitted when 0).
    /// Turned, `at` is the top-left of the rectangle the turned block covers, `width` and `height` stay the
    /// unturned block's, and a line's offsets are inside the unturned block.
    #[serde(skip_serializing_if = "is_zero")]
    pub rotate: u16,
}

/// Serde helper: a zero rotation is left out.
#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero(v: &u16) -> bool {
    *v == 0
}

/// Where a connector end attaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Attachment {
    /// The attachment point.
    pub point: Point,
    /// The side it sits on.
    pub side: Side,
    /// Position along the side after spacing, in thousandths of the side length.
    pub fraction: Num,
    /// True when placed by even spacing rather than authored.
    pub spaced: bool,
}

/// An axis-aligned or straight segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Segment {
    /// Start.
    pub from: Point,
    /// End.
    pub to: Point,
}

/// An exact cubic Bézier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Curve {
    /// Start.
    pub p0: Point,
    /// First control point.
    pub p1: Point,
    /// Second control point.
    pub p2: Point,
    /// End.
    pub p3: Point,
}

/// A hop where one connector crosses another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Hop {
    /// Index of the path segment that hops.
    pub segment: usize,
    /// Span start along the segment.
    pub from: Num,
    /// Span end along the segment.
    pub to: Num,
    /// Hop size.
    pub size: Num,
    /// Hop shape name.
    pub shape: String,
    /// True when several crossings were merged into this hop.
    pub merged: bool,
}

impl Hop {
    /// A hop.
    #[must_use]
    pub fn new(segment: usize, from: Num, to: Num, size: Num, shape: &str, merged: bool) -> Self {
        Self {
            segment,
            from,
            to,
            size,
            shape: shape.to_string(),
            merged,
        }
    }
}

/// One rounded bend: a quadratic Bézier from `from` to `to` with `control` as its control point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Corner {
    /// Index of the vertex in the polyline of `path` points (the first bend is 1).
    pub bend: usize,
    /// Where the curve starts, on the incoming segment.
    pub from: Point,
    /// The control point: the original vertex.
    pub control: Point,
    /// Where the curve ends, on the outgoing segment.
    pub to: Point,
}

/// A connector label's box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LabelBox {
    /// The label text.
    pub text: String,
    /// Its box in diagram space.
    pub r#box: Rect,
    /// Where on the path it sits.
    pub position: String,
}

/// A placed callout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CalloutGeometry {
    /// The box in diagram space.
    pub r#box: Rect,
    /// Its wrapped text.
    pub text: TextBox,
    /// The accent bar, on the side the lead-line leaves from (the left of a note).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bar: Option<Rect>,
    /// The lead-line to the target; absent for a note.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leader: Option<Leader>,
}

/// A numbered badge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MarkerBadge {
    /// The circle, or pill for a long label.
    pub r#box: Rect,
    /// The label, centered in it.
    pub label: TextBox,
}

/// The list of numbered notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LegendGeometry {
    /// The box in diagram space.
    pub r#box: Rect,
    /// The heading.
    pub title: TextBox,
    /// One row per note, in label order.
    pub entries: Vec<LegendEntry>,
}

/// A row of the legend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct LegendEntry {
    /// The badge.
    pub marker: MarkerBadge,
    /// The note's text.
    pub text: TextBox,
}

/// A straight lead-line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Leader {
    /// The end on the callout box.
    pub from: Point,
    /// The end on the target.
    pub to: Point,
    /// The marker at the target.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marker: Option<MarkerOutline>,
}

/// Whether a closed marker primitive is filled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MarkerFill {
    /// Filled with the stroke color.
    Line,
    /// Outline only.
    None,
}

/// One primitive of a marker outline, in diagram space.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MarkerPart {
    /// A closed polygon.
    Polygon {
        /// Vertices.
        points: Vec<Point>,
        /// Fill.
        fill: MarkerFill,
        /// `round` for the `soft` marker.
        #[serde(skip_serializing_if = "Option::is_none")]
        join: Option<String>,
    },
    /// An open polyline.
    Polyline {
        /// Vertices.
        points: Vec<Point>,
    },
    /// A circle.
    Circle {
        /// Center.
        center: Point,
        /// Radius.
        radius: Num,
        /// Fill.
        fill: MarkerFill,
    },
}

/// A marker at one end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MarkerOutline {
    /// Marker name.
    pub marker: String,
    /// Primitives.
    pub parts: Vec<MarkerPart>,
    /// Where a renderer ends the visible line.
    pub base: Point,
}

/// The markers at either end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Markers {
    /// At the start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<MarkerOutline>,
    /// At the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<MarkerOutline>,
}

/// One connector's resolved geometry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConnectorGeometry {
    /// Owning container id, or `root`.
    pub owner: String,
    /// Start attachment.
    pub start: Attachment,
    /// End attachment.
    pub end: Attachment,
    /// Straight or orthogonal segments (empty when `curve` is set).
    pub path: Vec<Segment>,
    /// The curve, for curve connectors.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<Curve>,
    /// Hops on orthogonal segments.
    pub hops: Vec<Hop>,
    /// Rounded bends (`route.radius`); absent when no bend is rounded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corners: Vec<Corner>,
    /// End markers.
    pub markers: Markers,
    /// Label boxes.
    pub labels: Vec<LabelBox>,
}
