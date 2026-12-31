//! Connectors: links between two attachments (data and validity only; geometry is feature 002).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Serialize, Serializer};

use crate::model::theme::{Scalar, Style};
use crate::value::{Length, Num, Ref, Value};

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
    /// Centered (default).
    #[default]
    Center,
    /// End-aligned.
    End,
}

impl LabelAlign {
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

/// A text label on a connector (FR-030).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Label {
    /// The text.
    pub text: String,
    /// Position along the path (default `mid`).
    #[serde(default, skip_serializing_if = "is_mid")]
    pub at: LabelPos,
    /// Displacement `[dx, dy]` of the label anchor point, in the connector's space.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<[Length; 2]>,
    /// Text alignment (default `center`).
    #[serde(default, skip_serializing_if = "is_center")]
    pub align: LabelAlign,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_mid(p: &LabelPos) -> bool {
    *p == LabelPos::Mid
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_center(a: &LabelAlign) -> bool {
    *a == LabelAlign::Center
}

/// How a connector is drawn between its ends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RouteStyle {
    /// Orthogonal segments (default).
    #[default]
    Elbow,
    /// A straight line.
    Straight,
    /// A smooth curve.
    Curve,
}

impl RouteStyle {
    /// All route styles.
    pub const ALL: [Self; 3] = [Self::Elbow, Self::Straight, Self::Curve];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Elbow => "elbow",
            Self::Straight => "straight",
            Self::Curve => "curve",
        }
    }
}

/// The side of an element a route leaves from or enters at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// Top.
    Top,
    /// Right.
    Right,
    /// Bottom.
    Bottom,
    /// Left.
    Left,
}

impl Side {
    /// All sides.
    pub const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

/// Route controls (FR-027).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Route {
    /// Route style (default `elbow`).
    #[serde(default, skip_serializing_if = "is_elbow")]
    pub style: RouteStyle,
    /// Explicit waypoints, each `[x, y]` in any value form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<[Value; 2]>,
    /// The side the route leaves the start from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exit: Option<Side>,
    /// The side the route enters the end at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enter: Option<Side>,
    /// Pinned segment coordinates by segment index.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub segments: BTreeMap<u32, Value>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_elbow(s: &RouteStyle) -> bool {
    *s == RouteStyle::Elbow
}

/// The end-marker catalog (FR-029a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub enum Marker {
    /// No marker.
    #[serde(rename = "none")]
    None,
    /// Filled arrow.
    #[serde(rename = "arrow")]
    Arrow,
    /// Open arrow.
    #[serde(rename = "arrow-open")]
    ArrowOpen,
    /// Vee.
    #[serde(rename = "vee")]
    Vee,
    /// Concave stealth arrow.
    #[serde(rename = "stealth")]
    Stealth,
    /// Soft (rounded tip) arrow.
    #[serde(rename = "soft")]
    Soft,
    /// Chevron.
    #[serde(rename = "chevron")]
    Chevron,
    /// Double chevron.
    #[serde(rename = "double-chevron")]
    DoubleChevron,
    /// Filled dot.
    #[serde(rename = "dot")]
    Dot,
    /// Open circle.
    #[serde(rename = "circle")]
    Circle,
    /// Square.
    #[serde(rename = "square")]
    Square,
    /// Bar.
    #[serde(rename = "bar")]
    Bar,
    /// Filled diamond.
    #[serde(rename = "diamond")]
    Diamond,
    /// Open diamond.
    #[serde(rename = "diamond-open")]
    DiamondOpen,
    /// Crow's-foot: none or one (circle and bar).
    #[serde(rename = "zero-or-one")]
    ZeroOrOne,
    /// Crow's-foot: exactly one (two bars).
    #[serde(rename = "exactly-one")]
    ExactlyOne,
    /// Crow's-foot: any number (circle and foot).
    #[serde(rename = "zero-or-many")]
    ZeroOrMany,
    /// Crow's-foot: at least one (bar and foot).
    #[serde(rename = "one-or-many")]
    OneOrMany,
}

impl Marker {
    /// Every marker, in documentation order.
    pub const ALL: [Self; 18] = [
        Self::None,
        Self::Arrow,
        Self::ArrowOpen,
        Self::Vee,
        Self::Stealth,
        Self::Soft,
        Self::Chevron,
        Self::DoubleChevron,
        Self::Dot,
        Self::Circle,
        Self::Square,
        Self::Bar,
        Self::Diamond,
        Self::DiamondOpen,
        Self::ZeroOrOne,
        Self::ExactlyOne,
        Self::ZeroOrMany,
        Self::OneOrMany,
    ];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Arrow => "arrow",
            Self::ArrowOpen => "arrow-open",
            Self::Vee => "vee",
            Self::Stealth => "stealth",
            Self::Soft => "soft",
            Self::Chevron => "chevron",
            Self::DoubleChevron => "double-chevron",
            Self::Dot => "dot",
            Self::Circle => "circle",
            Self::Square => "square",
            Self::Bar => "bar",
            Self::Diamond => "diamond",
            Self::DiamondOpen => "diamond-open",
            Self::ZeroOrOne => "zero-or-one",
            Self::ExactlyOne => "exactly-one",
            Self::ZeroOrMany => "zero-or-many",
            Self::OneOrMany => "one-or-many",
        }
    }
}

/// The markers at each end of a connector.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Ends {
    /// Marker at the start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Marker>,
    /// Marker at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Marker>,
}

/// How many rows of one end relate to one row of the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Cardinality {
    /// None or one.
    ZeroOrOne,
    /// Exactly one.
    ExactlyOne,
    /// Any number.
    ZeroOrMany,
    /// At least one.
    OneOrMany,
}

impl Cardinality {
    /// Every value.
    pub const ALL: [Self; 4] = [
        Self::ZeroOrOne,
        Self::ExactlyOne,
        Self::ZeroOrMany,
        Self::OneOrMany,
    ];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.marker().as_str()
    }

    /// The crow's-foot end marker.
    #[must_use]
    pub const fn marker(self) -> Marker {
        match self {
            Self::ZeroOrOne => Marker::ZeroOrOne,
            Self::ExactlyOne => Marker::ExactlyOne,
            Self::ZeroOrMany => Marker::ZeroOrMany,
            Self::OneOrMany => Marker::OneOrMany,
        }
    }

    /// The UML multiplicity text.
    #[must_use]
    pub const fn uml(self) -> &'static str {
        match self {
            Self::ZeroOrOne => "0..1",
            Self::ExactlyOne => "1",
            Self::ZeroOrMany => "0..*",
            Self::OneOrMany => "1..*",
        }
    }
}

/// How cardinality is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Notation {
    /// Crow's-foot end markers (default).
    #[default]
    Crowfoot,
    /// UML multiplicity labels.
    Uml,
}

impl Notation {
    /// Every value.
    pub const ALL: [Self; 2] = [Self::Crowfoot, Self::Uml];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Crowfoot => "crowfoot",
            Self::Uml => "uml",
        }
    }
}

/// The cardinality at each end of a connector.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Cardinalities {
    /// At the start.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Cardinality>,
    /// At the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Cardinality>,
    /// Notation; the style property `cardinality.notation` decides when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notation: Option<Notation>,
}

/// Line-jump behavior at crossings (FR-028).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Jumps {
    /// Neither hops nor is hopped.
    None,
    /// Hops over crossing lines.
    Over,
    /// Is hopped by crossing lines.
    Under,
}

impl Jumps {
    /// All values.
    pub const ALL: [Self; 3] = [Self::None, Self::Over, Self::Under];

    /// The file-format name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Over => "over",
            Self::Under => "under",
        }
    }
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
    /// Route controls.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route: Option<Route>,
    /// End markers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends: Option<Ends>,
    /// Relationship cardinality at each end (feature 008).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cardinality: Option<Cardinalities>,
    /// Line-jump behavior; the theme decides when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jumps: Option<Jumps>,
    /// Style classes, sorted and de-duplicated in canonical form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class: Vec<String>,
    /// Human-readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Accessible description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Text labels, sorted by (`at`, `text`) in canonical form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<Label>,
    /// Free-form metadata.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub meta: BTreeMap<String, Scalar>,
    /// Inline style overrides (cascade layer 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

pub(super) fn ser_ref<S: Serializer>(r: &Ref, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&r.to_string())
}

impl Connector {
    /// A connector with no labels or styling.
    #[must_use]
    pub fn new(from: Ref, to: Ref) -> Self {
        Self {
            from,
            to,
            route: None,
            ends: None,
            cardinality: None,
            jumps: None,
            class: Vec::new(),
            name: None,
            description: None,
            labels: Vec::new(),
            meta: BTreeMap::new(),
            style: None,
        }
    }
}
