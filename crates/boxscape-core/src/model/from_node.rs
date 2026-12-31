//! The error-accumulating reader from a [`Node`] tree to the typed model (research R2 amendment).
//!
//! Reading never stops at the first problem: every diagnostic is collected, the offending value is
//! skipped, and reading continues, so one pass reports everything (FR-038, SC-006).

use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, Location, code, nearest};
use crate::limits::Limits;
use crate::model::callout::{Callout, CalloutTarget, Legend, NoteMarker};
use crate::model::connector::{
    Cardinalities, Cardinality, Connector, Ends, Jumps, Label, LabelAlign, LabelPos, Marker,
    Notation, Route, RouteStyle, Side,
};
use crate::model::container::{
    Align, Container, ContainerKind, Direction, Justify, Layout, LayoutMode, Slot,
};
use crate::model::diagram::{Canvas, CanvasSize, Diagram, FORMAT_VERSION};
use crate::model::element::{Body, Edges, Element, Part, PartMap, Place, Position, Shape};
use crate::model::id::Id;
use crate::model::sequence::{
    Branch, Fragment, FragmentKind, Message, MessageKind, Note, NotePlace, Participant,
    ParticipantGroup, ParticipantKind, Reference, Sequence, Step,
};
use crate::model::svg::{Svg, SvgFit, SvgSource};
use crate::model::table::{
    Attribute, Cell, Column, ColumnAlign, ColumnWidth, Entity, Key, RowStyle, Table,
};
use crate::model::theme::{Rule, Scalar, SlotLayout, Style, ThemeDoc};
use crate::value::{Length, Num, Ref, Value, ValueCtx};
use crate::yaml::{Entry, Kind, Node, Span, Style as ScalarStyle};

/// Maps document property paths to source spans, so later passes can locate their diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanTable(BTreeMap<String, SpanInfo>);

/// A recorded position: where the value starts, and where its key (or list item) is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpanInfo {
    /// The key (for mapping entries) or the item (for sequence items).
    pub key: Span,
    /// The value; for collections this is the position of the first line.
    pub value: Span,
}

impl SpanTable {
    /// Adds every entry of `other` (paths are distinct because theme paths carry a `theme[..]` prefix).
    pub fn extend(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    /// The span info recorded for a property path such as `connectors.c1.to`.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&SpanInfo> {
        self.0.get(path)
    }

    /// A [`Location`] for `path`, pointing at the value for scalars and at the key otherwise.
    #[must_use]
    pub fn location(&self, path: &str, prefer_key: bool) -> Location {
        let mut loc = Location::new(path);
        loc.id = id_in_path(path.split('.'));
        if let Some(info) = self.0.get(path) {
            let span = if prefer_key { info.key } else { info.value };
            let span = if span.line == 0 { info.key } else { span };
            if span.line != 0 {
                loc.line = Some(span.line);
                loc.column = Some(span.column);
                loc.length = Some(span.length);
            }
        }
        loc
    }
}

/// The id of the element or connector a property path is inside: the nearest `elements.<id>`,
/// `connectors.<id>`, or `children.<id>` segment pair.
fn id_in_path<'a>(parts: impl Iterator<Item = &'a str>) -> Option<String> {
    let parts: Vec<&str> = parts.collect();
    let mut found = None;
    for (i, p) in parts.iter().enumerate() {
        let is_map = match *p {
            "elements" | "connectors" => i == 0,
            "children" => i > 0,
            _ => false,
        };
        if is_map {
            if let Some(id) = parts.get(i + 1) {
                found = Some((*id).to_string());
            }
        }
    }
    found
}

/// The reader's result: a best-effort diagram (absent when nothing could be interpreted).
#[derive(Debug, Clone)]
pub struct Read {
    /// The diagram, or `None` for a missing/unsupported version or a non-mapping document.
    pub diagram: Option<Diagram>,
    /// Every problem found.
    pub diagnostics: Vec<Diagnostic>,
    /// Source positions by property path.
    pub spans: SpanTable,
    /// Ids whose definition was dropped because of an error (so references to them are not also reported).
    pub skipped_ids: BTreeSet<Id>,
}

const DIAGRAM_FIELDS: &[&str] = &[
    "boxscape",
    "title",
    "description",
    "source",
    "theme",
    "tokens",
    "styles",
    "canvas",
    "elements",
    "connectors",
    "callouts",
    "markers",
    "legend",
];
const COMMON_FIELDS: &[&str] = &[
    "type",
    "class",
    "name",
    "description",
    "at",
    "anchor",
    "size",
    "min-size",
    "max-size",
    "margin",
    "order",
    "z",
    "meta",
    "style",
];
const BOX_FIELDS: &[&str] = &["icon", "shape", "text", "badge", "max-width"];
/// Whether a position map is a `text` or a `badge`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartKind {
    Text,
    Badge,
}

impl PartKind {
    const fn noun(self) -> &'static str {
        match self {
            Self::Text => "text zone",
            Self::Badge => "badge",
        }
    }

    const fn example(self) -> &'static str {
        match self {
            Self::Text => "text: Name",
            Self::Badge => "badge: \"3\"",
        }
    }

    const fn default_position(self) -> Position {
        match self {
            Self::Text => Position::Center,
            Self::Badge => Position::TopRight,
        }
    }

    const fn positions(self, shape: Shape) -> &'static [Position] {
        match self {
            Self::Text => shape.text_positions(),
            Self::Badge => shape.badge_positions(),
        }
    }

    const fn style_properties(self) -> &'static [&'static str] {
        match self {
            Self::Text => ZONE_STYLE,
            Self::Badge => BADGE_STYLE,
        }
    }
}

const PART_FIELDS: &[&str] = &["text", "class", "style"];
/// Style properties a text zone accepts (FR-025).
const ZONE_STYLE: &[&str] = &[
    "font.family",
    "font.size",
    "font.weight",
    "line.height",
    "opacity",
    "text.color",
];
/// Style properties a badge accepts: the zone ones plus its pill.
const BADGE_STYLE: &[&str] = &[
    "fill",
    "font.family",
    "font.size",
    "font.weight",
    "line.height",
    "opacity",
    "padding",
    "radius",
    "stroke",
    "stroke.width",
    "text.color",
];
const TEXT_FIELDS: &[&str] = &["text", "max-width"];
const ICON_FIELDS: &[&str] = &["icon", "text"];
/// The values of a step's keys, before its kind is decided.
#[derive(Default)]
struct StepParts {
    /// The message keys; `text` and `class` serve the other kinds too.
    message: Message,
    fragment: Option<FragmentKind>,
    steps: Vec<Step>,
    branches: Vec<Branch>,
    note: Option<String>,
    reference: Option<String>,
    divider: Option<String>,
    delay: Option<String>,
    over: Vec<Id>,
    left: Vec<Id>,
    right: Vec<Id>,
}

const SEQUENCE_FIELDS: &[&str] = &["autonumber", "participants", "groups", "steps"];
const PARTICIPANT_FIELDS: &[&str] = &["text", "kind", "icon", "class"];
const GROUP_FIELDS: &[&str] = &["text", "participants"];
const MESSAGE_FIELDS: &[&str] = &[
    "from",
    "to",
    "text",
    "type",
    "activate",
    "deactivate",
    "create",
    "destroy",
    "class",
];
const FRAGMENT_FIELDS: &[&str] = &["fragment", "text", "steps", "else", "class"];
const BRANCH_FIELDS: &[&str] = &["text", "steps"];
const NOTE_FIELDS: &[&str] = &["note", "over", "left-of", "right-of", "class"];
const REF_FIELDS: &[&str] = &["ref", "over", "class"];
const DIVIDER_FIELDS: &[&str] = &["divider"];
const DELAY_FIELDS: &[&str] = &["delay"];
const SVG_FIELDS: &[&str] = &["source", "fit", "anchors"];
const TABLE_FIELDS: &[&str] = &[
    "icon",
    "title",
    "columns",
    "rows",
    "row-styles",
    "max-width",
];
const ENTITY_FIELDS: &[&str] = &["icon", "title", "columns", "max-width"];
const COLUMN_FIELDS: &[&str] = &["header", "width", "align"];
const ATTRIBUTE_FIELDS: &[&str] = &["type", "key", "nullable", "references", "class", "style"];
const CELL_FIELDS: &[&str] = &["text", "badge", "class", "style"];
const ROW_STYLE_FIELDS: &[&str] = &["class", "style"];
const CONTAINER_FIELDS: &[&str] = &[
    "icon", "kind", "layout", "padding", "clip", "styles", "slots", "children",
];
const LAYOUT_FIELDS: &[&str] = &[
    "mode",
    "direction",
    "gap",
    "align",
    "justify",
    "columns",
    "wrap",
];
const CALLOUT_FIELDS: &[&str] = &[
    "text",
    "marker",
    "class",
    "description",
    "target",
    "at",
    "style",
];
const MARKER_FIELDS: &[&str] = &["label", "class", "description", "target", "style"];
const LEGEND_FIELDS: &[&str] = &["title", "at", "class", "style"];
const CONNECTOR_FIELDS: &[&str] = &[
    "from",
    "to",
    "route",
    "ends",
    "cardinality",
    "jumps",
    "class",
    "name",
    "description",
    "labels",
    "meta",
    "style",
];
const ROUTE_FIELDS: &[&str] = &["style", "via", "exit", "enter", "segments"];
const ENDS_FIELDS: &[&str] = &["from", "to"];
const CARDINALITY_FIELDS: &[&str] = &["from", "to", "notation"];
const LABEL_FIELDS: &[&str] = &["text", "at", "offset", "align"];
const CANVAS_FIELDS: &[&str] = &["size", "background"];
const RULE_FIELDS: &[&str] = &["select", "set"];
const THEME_FIELDS: &[&str] = &[
    "theme",
    "version",
    "extends",
    "tokens",
    "rules",
    "containers",
];

/// Accepted property names per structure, for the schema-agreement test.
#[must_use]
pub fn field_tables() -> BTreeMap<&'static str, Vec<&'static str>> {
    let element = |extra: &[&'static str]| {
        let mut v: Vec<&'static str> = COMMON_FIELDS.iter().chain(extra).copied().collect();
        v.sort_unstable();
        v
    };
    BTreeMap::from([
        ("diagram", DIAGRAM_FIELDS.to_vec()),
        ("element:box", element(BOX_FIELDS)),
        ("element:text", element(TEXT_FIELDS)),
        ("element:icon", element(ICON_FIELDS)),
        ("element:svg", element(SVG_FIELDS)),
        ("element:sequence", element(SEQUENCE_FIELDS)),
        ("participant", PARTICIPANT_FIELDS.to_vec()),
        ("participant-group", GROUP_FIELDS.to_vec()),
        ("step:message", MESSAGE_FIELDS.to_vec()),
        ("step:fragment", FRAGMENT_FIELDS.to_vec()),
        ("branch", BRANCH_FIELDS.to_vec()),
        ("step:note", NOTE_FIELDS.to_vec()),
        ("step:ref", REF_FIELDS.to_vec()),
        ("step:divider", DIVIDER_FIELDS.to_vec()),
        ("step:delay", DELAY_FIELDS.to_vec()),
        ("element:container", element(CONTAINER_FIELDS)),
        ("element:table", element(TABLE_FIELDS)),
        ("element:entity", element(ENTITY_FIELDS)),
        ("column", COLUMN_FIELDS.to_vec()),
        ("attribute", ATTRIBUTE_FIELDS.to_vec()),
        ("cell", CELL_FIELDS.to_vec()),
        ("row-style", ROW_STYLE_FIELDS.to_vec()),
        ("layout", LAYOUT_FIELDS.to_vec()),
        ("connector", CONNECTOR_FIELDS.to_vec()),
        ("label", LABEL_FIELDS.to_vec()),
        ("route", ROUTE_FIELDS.to_vec()),
        ("ends", ENDS_FIELDS.to_vec()),
        ("cardinality", CARDINALITY_FIELDS.to_vec()),
        ("canvas", CANVAS_FIELDS.to_vec()),
        ("rule", RULE_FIELDS.to_vec()),
        ("theme", THEME_FIELDS.to_vec()),
    ])
}

/// Element types delivered by later features, with the feature that adds each.
fn later_feature(ty: &str) -> Option<&'static str> {
    match ty {
        "icon" | "svg" | "mindmap" | "topic" => Some("005 (mind maps, icons, SVG)"),
        "callout" | "note" | "marker" | "legend" => {
            Some("the top-level callouts, markers and legend sections")
        }
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ElKind {
    Box,
    Text,
    Icon,
    Svg,
    Sequence,
    Container,
    Table,
    Entity,
}

struct Rd<'a> {
    diags: Vec<Diagnostic>,
    spans: BTreeMap<String, SpanInfo>,
    path: Vec<String>,
    newer_minor: bool,
    limits: &'a Limits,
    skipped: BTreeSet<Id>,
    element_total: usize,
    /// The next element read is a slot element (it has no placement, so no `anchor`).
    in_slot: bool,
}

/// Reads a parsed document into the model.
#[must_use]
pub fn read(root: &Node, limits: &Limits) -> Read {
    let mut rd = Rd {
        diags: Vec::new(),
        spans: BTreeMap::new(),
        path: Vec::new(),
        newer_minor: false,
        limits,
        skipped: BTreeSet::new(),
        element_total: 0,
        in_slot: false,
    };
    let mut diagram = rd.diagram(root);
    if let Some(d) = &mut diagram {
        d.normalize();
    }
    Read {
        diagram,
        diagnostics: rd.diags,
        spans: SpanTable(rd.spans),
        skipped_ids: rd.skipped,
    }
}

/// Reads a theme document. Every path in the diagnostics and the span table starts with `prefix`
/// (for example `theme[./acme.theme.yaml]`), so they cannot be confused with the diagram's own.
#[must_use]
pub fn read_theme(
    root: &Node,
    limits: &Limits,
    prefix: &str,
) -> (ThemeDoc, Vec<Diagnostic>, SpanTable) {
    let mut rd = Rd {
        diags: Vec::new(),
        spans: BTreeMap::new(),
        path: vec![prefix.to_string()],
        newer_minor: false,
        limits,
        skipped: BTreeSet::new(),
        element_total: 0,
        in_slot: false,
    };
    let doc = rd.theme_doc(root);
    (doc, rd.diags, SpanTable(rd.spans))
}

impl Rd<'_> {
    fn theme_doc(&mut self, root: &Node) -> ThemeDoc {
        let mut doc = ThemeDoc::default();
        let Some(entries) = self.entries(root, "a theme mapping with a 'theme' name") else {
            return doc;
        };
        self.unknown_fields(entries, THEME_FIELDS);
        if let Some(name) = self.required(entries, "theme", root.span, Self::string) {
            doc.theme = name;
        }
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "version" => doc.version = rd.integer(&e.value),
                    "extends" => doc.extends = rd.string_list(&e.value),
                    "tokens" => doc.tokens = rd.scalar_map(&e.value),
                    "rules" => doc.rules = rd.rules(&e.value),
                    "containers" => doc.containers = rd.containers(&e.value),
                    _ => {}
                }
            });
        }
        doc
    }

    fn containers(&mut self, node: &Node) -> BTreeMap<String, BTreeMap<String, SlotLayout>> {
        let mut out = BTreeMap::new();
        let Some(kinds) = self.entries(node, "a mapping of container kinds") else {
            return out;
        };
        for k in kinds {
            let slots = self.at(k.key.clone(), |rd| {
                rd.record(k.key_span, k.value.span);
                let mut slots = BTreeMap::new();
                if let Some(entries) = rd.entries(&k.value, "a mapping of slot layouts") {
                    for s in entries {
                        let layout = rd.at(s.key.clone(), |rd| {
                            rd.record(s.key_span, s.value.span);
                            rd.style(&s.value)
                        });
                        slots.insert(s.key.clone(), layout);
                    }
                }
                slots
            });
            out.insert(k.key.clone(), slots);
        }
        out
    }

    fn path_string(&self) -> String {
        self.path.join(".")
    }

    fn loc(&self, span: Span) -> Location {
        let mut l = Location::new(self.path_string());
        l.id = id_in_path(self.path.iter().map(String::as_str));
        if span.line != 0 {
            l.line = Some(span.line);
            l.column = Some(span.column);
            l.length = Some(span.length);
        }
        l
    }

    fn push(&mut self, d: Diagnostic, span: Span) {
        let loc = self.loc(span);
        self.diags.push(d.at(loc));
    }

    fn err(&mut self, code: &str, span: Span, message: impl Into<String>, hint: impl Into<String>) {
        self.push(Diagnostic::coded(code, message).with_hint(hint), span);
    }

    fn record(&mut self, key: Span, value: Span) {
        self.spans
            .insert(self.path_string(), SpanInfo { key, value });
    }

    /// Runs `f` with `segment` pushed on the path.
    fn at<T>(&mut self, segment: impl Into<String>, f: impl FnOnce(&mut Self) -> T) -> T {
        self.path.push(segment.into());
        let out = f(self);
        self.path.pop();
        out
    }

    fn describe(node: &Node) -> &'static str {
        match node.kind {
            Kind::Null => "nothing",
            Kind::Scalar { .. } => "a scalar",
            Kind::Map(_) => "a mapping",
            Kind::Seq { .. } => "a list",
        }
    }

    fn wrong_type(&mut self, node: &Node, expected: &str) {
        if node.invalid {
            return;
        }
        let found = Self::describe(node);
        self.err(
            code::SCHEMA_WRONG_TYPE,
            node.span,
            format!("Expected {expected}, found {found}."),
            format!("Write {expected} here."),
        );
    }

    /// A mapping's entries; `Null` reads as empty.
    fn entries<'n>(&mut self, node: &'n Node, what: &str) -> Option<&'n [Entry]> {
        match &node.kind {
            Kind::Map(e) => Some(e),
            Kind::Null => Some(&[]),
            _ => {
                self.wrong_type(node, what);
                None
            }
        }
    }

    /// A list's items; `Null` reads as empty.
    fn items<'n>(&mut self, node: &'n Node, what: &str) -> Option<&'n [Node]> {
        match &node.kind {
            Kind::Seq { items, .. } => Some(items),
            Kind::Null => Some(&[]),
            _ => {
                self.wrong_type(node, what);
                None
            }
        }
    }

    fn unknown_fields(&mut self, entries: &[Entry], allowed: &[&str]) {
        self.unknown_fields_with(entries, allowed, &[]);
    }

    /// Like [`Self::unknown_fields`], with a fixed hint for some keys.
    fn unknown_fields_with(&mut self, entries: &[Entry], allowed: &[&str], hints: &[(&str, &str)]) {
        for e in entries {
            if allowed.contains(&e.key.as_str()) {
                continue;
            }
            let hint = hints.iter().find(|(k, _)| *k == e.key).map_or_else(
                || {
                    nearest(allowed.iter().copied(), &e.key).map_or_else(
                        || format!("Valid properties here: {}.", allowed.join(", ")),
                        |n| format!("Did you mean '{n}'?"),
                    )
                },
                |(_, h)| (*h).to_string(),
            );
            let (c, msg) = if self.newer_minor {
                (
                    code::VERSION_UNKNOWN_PROPERTY,
                    format!(
                        "Property '{}' is not known to this version and is ignored.",
                        e.key
                    ),
                )
            } else {
                (
                    code::SCHEMA_UNKNOWN_PROPERTY,
                    format!("Unknown property '{}'.", e.key),
                )
            };
            let loc = self.at(e.key.clone(), |rd| rd.loc(e.key_span));
            self.diags
                .push(Diagnostic::coded(c, msg).with_hint(hint).at(loc));
        }
    }

    fn text<'n>(&mut self, node: &'n Node) -> Option<&'n str> {
        if let Kind::Scalar { value, .. } = &node.kind {
            Some(value)
        } else {
            self.wrong_type(node, "text");
            None
        }
    }

    fn string(&mut self, node: &Node) -> Option<String> {
        self.text(node).map(str::to_string)
    }

    fn integer(&mut self, node: &Node) -> Option<i64> {
        let text = self.text(node)?;
        if let Ok(n) = text.parse::<i64>() {
            return Some(n);
        }
        self.err(
            code::SCHEMA_WRONG_TYPE,
            node.span,
            format!("Expected an integer, found '{text}'."),
            "Write a whole number such as 0 or 3.",
        );
        None
    }

    fn enumeration<T: Copy>(&mut self, node: &Node, table: &[(&str, T)]) -> Option<T> {
        let text = self.text(node)?;
        if let Some((_, v)) = table.iter().find(|(n, _)| *n == text) {
            return Some(*v);
        }
        let names: Vec<&str> = table.iter().map(|(n, _)| *n).collect();
        let hint = nearest(names.iter().copied(), text).map_or_else(
            || format!("Valid values: {}.", names.join(", ")),
            |n| format!("Did you mean '{n}'?"),
        );
        self.err(
            code::SCHEMA_BAD_ENUM,
            node.span,
            format!("'{text}' is not a valid value here."),
            hint,
        );
        None
    }

    fn scalar(&mut self, node: &Node) -> Option<Scalar> {
        if let Kind::Seq { items, .. } = &node.kind {
            let mut out = Vec::new();
            for (i, item) in items.iter().enumerate() {
                if matches!(item.kind, Kind::Seq { .. } | Kind::Map(_)) {
                    self.wrong_type(item, "a text, number, or true/false value");
                    continue;
                }
                let v = self.at(i.to_string(), |rd| rd.scalar(item));
                out.extend(v);
            }
            return Some(Scalar::List(out));
        }
        let Kind::Scalar { value, style } = &node.kind else {
            self.wrong_type(node, "a text, number, true/false, or list value");
            return None;
        };
        if matches!(style, ScalarStyle::Plain) {
            if value == "true" || value == "false" {
                return Some(Scalar::Bool(value == "true"));
            }
            if let Ok(n) = Num::parse(value) {
                return Some(Scalar::Number(n));
            }
        }
        Some(Scalar::Text(value.clone()))
    }

    fn scalar_map(&mut self, node: &Node) -> BTreeMap<String, Scalar> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping") else {
            return out;
        };
        for e in entries {
            let v = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.scalar(&e.value)
            });
            if let Some(v) = v {
                out.insert(e.key.clone(), v);
            }
        }
        out
    }

    fn style(&mut self, node: &Node) -> Style {
        Style(self.scalar_map(node))
    }

    fn string_list(&mut self, node: &Node) -> Vec<String> {
        let Some(items) = self.items(node, "a list of text values") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let s = self.at(i.to_string(), |rd| {
                rd.record(item.span, item.span);
                rd.string(item)
            });
            out.extend(s);
        }
        out
    }

    fn classes(&mut self, node: &Node) -> Vec<String> {
        let list = self.string_list(node);
        let mut ok = Vec::new();
        for (i, c) in list.into_iter().enumerate() {
            let valid = c.chars().next().is_some_and(|f| f.is_ascii_alphabetic())
                && c.chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
            if valid {
                ok.push(c);
            } else {
                let span = match &node.kind {
                    Kind::Seq { items, .. } => items.get(i).map_or(node.span, |n| n.span),
                    _ => node.span,
                };
                self.err(
                    code::SCHEMA_BAD_VALUE,
                    span,
                    format!("'{c}' is not a valid class name."),
                    "Class names start with a letter and use letters, digits, '_' and '-'.",
                );
            }
        }
        ok
    }

    fn pair<T>(
        &mut self,
        node: &Node,
        mut item: impl FnMut(&mut Self, &Node) -> Option<T>,
    ) -> Option<[T; 2]> {
        let Kind::Seq { items, .. } = &node.kind else {
            self.wrong_type(node, "a pair such as [x, y]");
            return None;
        };
        if items.len() != 2 {
            self.err(
                code::SCHEMA_WRONG_TYPE,
                node.span,
                format!("Expected 2 values, found {}.", items.len()),
                "Write exactly two values, for example [120, 40].",
            );
            return None;
        }
        let a = self.at("0", |rd| {
            let n = items.first()?;
            rd.record(n.span, n.span);
            item(rd, n)
        });
        let b = self.at("1", |rd| {
            let n = items.get(1)?;
            rd.record(n.span, n.span);
            item(rd, n)
        });
        Some([a?, b?])
    }

    fn value(&mut self, node: &Node, ctx: ValueCtx) -> Option<Value> {
        let text = self.text(node)?;
        match Value::parse(text, &ctx) {
            Ok(v) => Some(v),
            Err(d) => {
                self.push(d, node.span);
                None
            }
        }
    }

    /// Reads `anchor: [h, v]`: two of `start`, `center`, `end`.
    fn anchor(&mut self, node: &Node) -> Option<[Place; 2]> {
        self.pair(node, |rd, n| {
            let text = rd.text(n)?;
            if let Some(p) = Place::ALL.iter().find(|p| p.as_str() == text) {
                return Some(*p);
            }
            let words = match text {
                "left" | "top" => Some("start"),
                "right" | "bottom" => Some("end"),
                "middle" => Some("center"),
                _ => None,
            };
            let mut hint = String::from("Valid values: start, center, end.");
            if let Some(w) = words {
                hint = format!(
                    "'{text}' is '{w}' here (start is left or top, end is right or bottom). {hint}"
                );
            }
            rd.err(
                code::SCHEMA_BAD_ENUM,
                n.span,
                format!("'{text}' is not a valid anchor value."),
                hint,
            );
            None
        })
    }

    fn value_pair(&mut self, node: &Node, ctx: ValueCtx) -> Option<[Value; 2]> {
        self.pair(node, |rd, n| rd.value(n, ctx))
    }

    fn length(&mut self, node: &Node) -> Option<Length> {
        let text = self.text(node)?;
        match Length::parse(text) {
            Ok(v) => Some(v),
            Err(d) => {
                self.push(d, node.span);
                None
            }
        }
    }

    fn margin(&mut self, node: &Node) -> Option<Edges> {
        match &node.kind {
            Kind::Scalar { .. } => self.length(node).map(Edges::All),
            Kind::Seq { items, .. } if items.len() == 4 => {
                let mut out = Vec::new();
                for (i, n) in items.iter().enumerate() {
                    let l = self.at(i.to_string(), |rd| {
                        rd.record(n.span, n.span);
                        rd.length(n)
                    });
                    out.extend(l);
                }
                <[Length; 4]>::try_from(out).ok().map(Edges::Each)
            }
            Kind::Seq { items, .. } => {
                self.err(
                    code::SCHEMA_WRONG_TYPE,
                    node.span,
                    format!(
                        "Expected 4 values [top, right, bottom, left], found {}.",
                        items.len()
                    ),
                    "Write one length, or exactly four.",
                );
                None
            }
            _ => {
                self.wrong_type(node, "a length or [top, right, bottom, left]");
                None
            }
        }
    }

    fn id_key(&mut self, e: &Entry) -> Option<Id> {
        match Id::parse(&e.key) {
            Ok(id) => Some(id),
            Err(d) => {
                let loc = self.loc(e.key_span);
                self.diags.push(d.at(loc));
                None
            }
        }
    }

    fn diagram(&mut self, root: &Node) -> Option<Diagram> {
        let entries = match &root.kind {
            Kind::Map(e) => e,
            Kind::Null => {
                self.err(
                    code::VERSION_MISSING,
                    root.span,
                    "The document is empty.",
                    "Start the document with: boxscape: \"0.1\"",
                );
                return None;
            }
            _ => {
                self.wrong_type(root, "a mapping with a 'boxscape' version at the top");
                return None;
            }
        };
        let header = entries.iter().find(|e| e.key == "boxscape");
        let version = self.header(header, root.span)?;
        self.newer_minor = version.1 > FORMAT_VERSION.1;
        self.unknown_fields(entries, DIAGRAM_FIELDS);
        let mut d = Diagram::new();
        d.boxscape = format!("{}.{}", version.0, version.1);
        for e in entries {
            self.at(e.key.clone(), |rd| rd.diagram_field(&mut d, e));
        }
        Some(d)
    }

    /// Parses the `boxscape` header; `None` stops all interpretation.
    fn header(&mut self, header: Option<&Entry>, fallback: Span) -> Option<(u32, u32)> {
        let Some(h) = header else {
            self.err(
                code::VERSION_MISSING,
                fallback,
                "The 'boxscape' version property is missing.",
                "Add boxscape: \"0.1\" as the first property.",
            );
            return None;
        };
        self.path.push("boxscape".into());
        self.record(h.key_span, h.value.span);
        let parsed = self.text(&h.value).map(|t| {
            let (maj, min) = t.split_once('.').unwrap_or((t, ""));
            let ok =
                |s: &str| !s.is_empty() && s.len() <= 4 && s.chars().all(|c| c.is_ascii_digit());
            if ok(maj) && ok(min) {
                (
                    t.to_string(),
                    maj.parse::<u32>().ok(),
                    min.parse::<u32>().ok(),
                )
            } else {
                (t.to_string(), None, None)
            }
        });
        self.path.pop();
        let (text, major, minor) = parsed?;
        let (Some(major), Some(minor)) = (major, minor) else {
            self.path.push("boxscape".into());
            self.err(
                code::VERSION_UNSUPPORTED,
                h.value.span,
                format!("'{text}' is not a version of the form MAJOR.MINOR."),
                format!(
                    "Write boxscape: \"{}.{}\".",
                    FORMAT_VERSION.0, FORMAT_VERSION.1
                ),
            );
            self.path.pop();
            return None;
        };
        if major != FORMAT_VERSION.0 {
            self.path.push("boxscape".into());
            self.err(
                code::VERSION_UNSUPPORTED,
                h.value.span,
                format!(
                    "Format version {major}.{minor} is not supported by this tool (it reads {}.x).",
                    FORMAT_VERSION.0
                ),
                "Use a tool version that supports this format, or migrate the document.",
            );
            self.path.pop();
            return None;
        }
        Some((major, minor))
    }

    fn diagram_field(&mut self, d: &mut Diagram, e: &Entry) {
        self.record(e.key_span, e.value.span);
        let v = &e.value;
        match e.key.as_str() {
            "title" => d.title = self.string(v),
            "description" => d.description = self.string(v),
            "source" => d.source = self.string(v),
            "theme" => d.theme = self.string_list(v),
            "tokens" => d.tokens = self.scalar_map(v),
            "styles" => d.styles = self.rules(v),
            "canvas" => d.canvas = self.canvas(v),
            "elements" => d.elements = self.elements(v),
            "connectors" => d.connectors = self.connectors(v),
            "callouts" => d.callouts = self.callouts(v),
            "markers" => d.markers = self.markers(v),
            "legend" => d.legend = self.legend(v),
            _ => {}
        }
    }

    fn rules(&mut self, node: &Node) -> Vec<Rule> {
        let Some(items) = self.items(node, "a list of rules") else {
            return Vec::new();
        };
        if let Some(d) = self.limits.check_rules(items.len()) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let rule = self.at(i.to_string(), |rd| {
                rd.record(item.span, item.span);
                let entries = rd.entries(item, "a rule with 'select' and 'set'")?;
                rd.unknown_fields(entries, RULE_FIELDS);
                let select = rd.required(entries, "select", item.span, Self::string);
                let set = entries.iter().find(|e| e.key == "set").map(|e| {
                    rd.at("set", |rd| {
                        rd.record(e.key_span, e.value.span);
                        rd.style(&e.value)
                    })
                });
                if set.is_none() {
                    rd.err(
                        code::SCHEMA_MISSING_PROPERTY,
                        item.span,
                        "Rule has no 'set'.",
                        "Add a 'set:' mapping of style properties.",
                    );
                }
                Some(Rule {
                    select: select?,
                    set: set?,
                })
            });
            out.extend(rule);
        }
        out
    }

    /// Reads a required property, reporting `schema.missing_property` when absent.
    fn required<T>(
        &mut self,
        entries: &[Entry],
        key: &str,
        parent: Span,
        read: impl FnOnce(&mut Self, &Node) -> Option<T>,
    ) -> Option<T> {
        let Some(e) = entries.iter().find(|e| e.key == key) else {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                parent,
                format!("Missing required property '{key}'."),
                format!("Add '{key}:' here."),
            );
            return None;
        };
        self.at(key, |rd| {
            rd.record(e.key_span, e.value.span);
            read(rd, &e.value)
        })
    }

    fn canvas(&mut self, node: &Node) -> Option<Canvas> {
        let entries = self.entries(node, "a mapping with 'size' and/or 'background'")?;
        self.unknown_fields(entries, CANVAS_FIELDS);
        let mut c = Canvas::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "size" => c.size = rd.canvas_size(&e.value).unwrap_or_default(),
                    "background" => c.background = rd.string(&e.value),
                    _ => {}
                }
            });
        }
        Some(c)
    }

    fn canvas_size(&mut self, node: &Node) -> Option<CanvasSize> {
        if matches!(&node.kind, Kind::Scalar { value, .. } if value == "auto") {
            return Some(CanvasSize::Auto);
        }
        let nums = self.pair(node, |rd, n| {
            let t = rd.text(n)?;
            match Num::parse(t) {
                Ok(v) if v.thousandths() >= 0 => Some(v),
                Ok(_) => {
                    rd.err(
                        code::SCHEMA_BAD_VALUE,
                        n.span,
                        "A canvas size cannot be negative.",
                        "Use a length of at least 0.",
                    );
                    None
                }
                Err(d) => {
                    rd.push(d, n.span);
                    None
                }
            }
        })?;
        Some(CanvasSize::Fixed(nums[0], nums[1]))
    }

    fn elements(&mut self, node: &Node) -> IndexMap<Id, Element> {
        let mut out = IndexMap::new();
        let Some(entries) = self.entries(node, "a mapping of id to element") else {
            return out;
        };
        self.element_total += entries.len();
        if let Some(d) = self.limits.check_elements(self.element_total) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return out;
        }
        for e in entries {
            let Some(id) = self.at(e.key.clone(), |rd| rd.id_key(e)) else {
                continue;
            };
            let el = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.element(&e.value)
            });
            match el {
                Some(el) => {
                    out.insert(id, el);
                }
                None => {
                    self.skipped.insert(id);
                }
            }
        }
        out
    }

    fn element(&mut self, node: &Node) -> Option<Element> {
        let in_slot = std::mem::take(&mut self.in_slot);
        let entries = self.entries(node, "an element mapping")?;
        let ty_entry = entries.iter().find(|e| e.key == "type");
        let Some(ty_entry) = ty_entry else {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                node.span,
                "Element has no 'type'.",
                "Add type: box, container, text, table, or entity.",
            );
            self.unknown_fields(entries, COMMON_FIELDS);
            return None;
        };
        let ty = self.at("type", |rd| {
            rd.record(ty_entry.key_span, ty_entry.value.span);
            rd.string(&ty_entry.value)
        })?;
        let (extra, kind): (&[&str], ElKind) = match ty.as_str() {
            "box" => (BOX_FIELDS, ElKind::Box),
            "text" => (TEXT_FIELDS, ElKind::Text),
            "icon" => (ICON_FIELDS, ElKind::Icon),
            "svg" => (SVG_FIELDS, ElKind::Svg),
            "sequence" => (SEQUENCE_FIELDS, ElKind::Sequence),
            "container" => (CONTAINER_FIELDS, ElKind::Container),
            "table" => (TABLE_FIELDS, ElKind::Table),
            "entity" => (ENTITY_FIELDS, ElKind::Entity),
            other => {
                let (msg, hint) = later_feature(other).map_or_else(
                    || {
                        let known = ["box", "container", "text", "icon", "svg", "sequence", "table", "entity"];
                        let h = nearest(known, other).map_or_else(
                            || {
                                "Valid types in this version: box, container, text, icon, svg, sequence, table, entity."
                                    .to_string()
                            },
                            |n| format!("Did you mean '{n}'?"),
                        );
                        (format!("'{other}' is not a valid element type."), h)
                    },
                    |f| {
                        (
                            format!("Element type '{other}' is not available yet."),
                            format!("It is planned for feature {f}."),
                        )
                    },
                );
                self.at("type", |rd| {
                    rd.err(code::SCHEMA_BAD_ENUM, ty_entry.value.span, msg, hint);
                });
                return None;
            }
        };
        let allowed: Vec<&str> = COMMON_FIELDS
            .iter()
            .chain(extra)
            .copied()
            .filter(|f| !(in_slot && matches!(*f, "anchor" | "badge")))
            .collect();
        if in_slot {
            let hints = [
                (
                    "anchor",
                    "A slot element is placed by its container's slot layout, so it has no placement properties. Place the container instead.",
                ),
                (
                    "badge",
                    "A slot element has no id, so it cannot carry a badge. Put the badge on a box in 'children' instead.",
                ),
            ];
            self.unknown_fields_with(entries, &allowed, &hints);
        } else {
            self.unknown_fields(entries, &allowed);
        }
        self.element_fields(entries, node.span, kind)
    }

    #[allow(clippy::too_many_lines)]
    fn element_fields(&mut self, entries: &[Entry], span: Span, kind: ElKind) -> Option<Element> {
        let is_box = kind == ElKind::Box;
        let mut cont = Container::default();
        let mut shape = Shape::Rectangle;
        let mut text: Option<String> = None;
        let mut text_node: Option<&Node> = None;
        let mut badge_node: Option<&Node> = None;
        let mut title: Option<String> = None;
        let mut icon: Option<String> = None;
        let mut source: Option<SvgSource> = None;
        let mut fit = SvgFit::default();
        let mut art_anchors = IndexMap::new();
        let mut autonumber = false;
        let mut participants = IndexMap::new();
        let mut groups = IndexMap::new();
        let mut steps = None;
        let mut columns: Option<&Node> = None;
        let mut rows: Option<&Node> = None;
        let mut row_styles: Option<&Node> = None;
        let is_tabular = matches!(kind, ElKind::Table | ElKind::Entity);
        let mut el = Element::new(Body::Text {
            text: String::new(),
        });
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| {
                if e.key != "type" {
                    rd.record(e.key_span, v.span);
                }
                match e.key.as_str() {
                    "class" => el.class = rd.classes(v),
                    "name" => el.name = rd.string(v),
                    "description" => el.description = rd.string(v),
                    "shape" if is_box => {
                        let table: Vec<(&str, Shape)> =
                            Shape::ALL.iter().map(|s| (s.as_str(), *s)).collect();
                        shape = rd.enumeration(v, &table).unwrap_or(shape);
                    }
                    "text" if is_box => text_node = Some(v),
                    "text" => text = rd.string(v),
                    "icon" if !matches!(kind, ElKind::Text | ElKind::Svg | ElKind::Sequence) => {
                        icon = rd.string(v);
                    }
                    "autonumber" if kind == ElKind::Sequence => {
                        autonumber = rd.boolean(v).unwrap_or(false);
                    }
                    "participants" if kind == ElKind::Sequence => {
                        participants = rd.id_map(v, Rd::participant);
                    }
                    "groups" if kind == ElKind::Sequence => {
                        groups = rd.id_map(v, Rd::participant_group);
                    }
                    "steps" if kind == ElKind::Sequence => steps = Some(rd.steps(v, 0)),
                    "source" if kind == ElKind::Svg => source = rd.svg_source(v),
                    "fit" if kind == ElKind::Svg => {
                        let table = [("contain", SvgFit::Contain), ("stretch", SvgFit::Stretch)];
                        fit = rd.enumeration(v, &table).unwrap_or_default();
                    }
                    "anchors" if kind == ElKind::Svg => {
                        art_anchors = rd.id_map(v, |rd, n| rd.pair(n, Rd::number));
                    }
                    "title" if is_tabular => title = rd.string(v),
                    "columns" if is_tabular => columns = Some(v),
                    "rows" if kind == ElKind::Table => rows = Some(v),
                    "row-styles" if kind == ElKind::Table => row_styles = Some(v),
                    "badge" if is_box => badge_node = Some(v),
                    "at" => el.at = rd.value_pair(v, ValueCtx::element_position()),
                    "anchor" => el.anchor = rd.anchor(v),
                    "size" => el.size = rd.value_pair(v, ValueCtx::size()),
                    "min-size" => el.min_size = rd.value_pair(v, ValueCtx::element_position()),
                    "max-size" => el.max_size = rd.value_pair(v, ValueCtx::element_position()),
                    "max-width"
                        if matches!(
                            kind,
                            ElKind::Box | ElKind::Text | ElKind::Table | ElKind::Entity
                        ) =>
                    {
                        el.max_width = rd.length(v);
                    }
                    "margin" => el.margin = rd.margin(v),
                    "order" => el.order = rd.integer(v).unwrap_or(0),
                    "z" => el.z = rd.integer(v).unwrap_or(0),
                    "meta" => el.meta = rd.scalar_map(v),
                    "style" => el.style = Some(rd.style(v)),
                    "kind" if kind == ElKind::Container => {
                        let table: Vec<(&str, ContainerKind)> = ContainerKind::ALL
                            .iter()
                            .map(|k| (k.as_str(), *k))
                            .collect();
                        cont.kind = rd.enumeration(v, &table).unwrap_or_default();
                    }
                    "layout" if kind == ElKind::Container => cont.layout = rd.layout(v),
                    "padding" if kind == ElKind::Container => cont.padding = rd.margin(v),
                    "clip" if kind == ElKind::Container => {
                        cont.clip = rd.boolean(v).unwrap_or(false);
                    }
                    "styles" if kind == ElKind::Container => cont.styles = rd.rules(v),
                    "slots" if kind == ElKind::Container => cont.slots = rd.slots(v),
                    "children" if kind == ElKind::Container => cont.children = rd.elements(v),
                    _ => {}
                }
            });
        }
        let text_parts =
            text_node.and_then(|n| self.at("text", |rd| rd.parts(n, shape, PartKind::Text)));
        let badge =
            badge_node.and_then(|n| self.at("badge", |rd| rd.parts(n, shape, PartKind::Badge)));
        // An icon goes before a text, so there must be one.
        if icon.is_some() {
            let missing = match kind {
                ElKind::Box => (!text_parts
                    .as_ref()
                    .is_some_and(|p| p.0.keys().eq([&crate::model::Position::Center])))
                .then_some("text"),
                ElKind::Container => (!matches!(cont.slots.get("title"), Some(Slot::Text(_))))
                    .then_some("slots.title"),
                ElKind::Table => title.is_none().then_some("title"),
                ElKind::Text | ElKind::Icon | ElKind::Svg | ElKind::Sequence | ElKind::Entity => {
                    None
                }
            };
            if let Some(field) = missing {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    span,
                    format!("An element with 'icon' needs '{field}' as plain text."),
                    "Add the text the icon goes before, or use type: icon.",
                );
                return None;
            }
        }
        el.body = if kind == ElKind::Container {
            cont.icon = icon;
            Body::Container(cont)
        } else if is_tabular {
            let Some(columns) = columns else {
                self.no_columns(span);
                return None;
            };
            if kind == ElKind::Table {
                let mut table = self.table(title, columns, rows, row_styles)?;
                table.icon = icon;
                Body::Table(table)
            } else {
                let columns = self.at("columns", |rd| rd.id_map(columns, Rd::attribute));
                if columns.is_empty() {
                    self.no_columns(span);
                    return None;
                }
                Body::Entity(Entity {
                    title,
                    columns,
                    icon,
                })
            }
        } else if is_box {
            Body::Box {
                shape,
                text: text_parts,
                badge,
                icon,
            }
        } else if kind == ElKind::Sequence {
            if participants.is_empty() || steps.is_none() {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    span,
                    "A sequence element needs 'participants' and 'steps'.",
                    "Add participants: (id to name) and steps: (the messages in order).",
                );
                return None;
            }
            Body::Sequence(Sequence {
                autonumber,
                participants,
                groups,
                steps: steps.unwrap_or_default(),
            })
        } else if kind == ElKind::Svg {
            let Some(source) = source else {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    span,
                    "An svg element needs 'source'.",
                    "Add source: with inline: (the SVG) or file: (a ./ path).",
                );
                return None;
            };
            Body::Svg(Svg {
                source,
                fit,
                anchors: art_anchors,
            })
        } else if kind == ElKind::Icon {
            let Some(icon) = icon else {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    span,
                    "An icon element needs 'icon'.",
                    "Add icon: library:name, such as lucide:globe.",
                );
                return None;
            };
            Body::Icon { icon, text }
        } else {
            let Some(t) = text else {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    span,
                    "A text element needs 'text'.",
                    "Add text: with the content to show.",
                );
                return None;
            };
            Body::Text { text: t }
        };
        Some(el)
    }

    fn no_columns(&mut self, span: Span) {
        self.err(
            code::SCHEMA_MISSING_PROPERTY,
            span,
            "A table or entity needs at least one column.",
            "Add columns: with one entry per column, for example name: Name.",
        );
    }

    /// A mapping from id to `T`, in authored order.
    fn id_map<T>(
        &mut self,
        node: &Node,
        mut item: impl FnMut(&mut Self, &Node) -> Option<T>,
    ) -> IndexMap<Id, T> {
        let mut out = IndexMap::new();
        let Some(entries) = self.entries(node, "a mapping of id to value") else {
            return out;
        };
        for e in entries {
            let v = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match Id::parse(&e.key) {
                    Ok(id) => item(rd, &e.value).map(|v| (id, v)),
                    Err(d) => {
                        rd.push(d, e.key_span);
                        None
                    }
                }
            });
            out.extend(v);
        }
        out
    }

    /// Counts `n` rows or cells against the element limit; false when over it.
    fn count_parts(&mut self, n: usize, span: Span) -> bool {
        self.element_total += n;
        if let Some(d) = self.limits.check_elements(self.element_total) {
            let loc = self.loc(span);
            self.diags.push(d.at(loc));
            return false;
        }
        true
    }

    fn table(
        &mut self,
        title: Option<String>,
        columns: &Node,
        rows: Option<&Node>,
        row_styles: Option<&Node>,
    ) -> Option<Table> {
        let span = columns.span;
        let columns = self.at("columns", |rd| rd.id_map(columns, Rd::column));
        if columns.is_empty() {
            self.no_columns(span);
            return None;
        }
        let rows = rows.map_or_else(IndexMap::new, |n| {
            self.at("rows", |rd| {
                rd.id_map(n, |rd, row| {
                    let cells = rd.id_map(row, Rd::cell);
                    rd.count_parts(cells.len() + 1, row.span).then_some(cells)
                })
            })
        });
        let row_styles = row_styles.map_or_else(IndexMap::new, |n| {
            self.at("row-styles", |rd| rd.id_map(n, Rd::row_style))
        });
        Some(Table {
            icon: None,
            title,
            columns,
            rows,
            row_styles,
        })
    }

    fn number(&mut self, node: &Node) -> Option<Num> {
        let text = self.text(node)?;
        match Num::parse(text) {
            Ok(n) => Some(n),
            Err(d) => {
                self.push(d, node.span);
                None
            }
        }
    }

    /// Reads `source:`, exactly one of `inline:` and `file:`.
    fn svg_source(&mut self, node: &Node) -> Option<SvgSource> {
        let entries = self.entries(node, "a mapping with inline: or file:")?;
        self.unknown_fields(entries, &["inline", "file"]);
        let mut found = Vec::new();
        for e in entries {
            let text = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.string(&e.value)
            });
            match (e.key.as_str(), text) {
                ("inline", Some(t)) => found.push(SvgSource::Inline(t)),
                ("file", Some(t)) => found.push(SvgSource::File(t)),
                _ => {}
            }
        }
        if found.len() != 1 {
            self.err(
                code::SCHEMA_WRONG_TYPE,
                node.span,
                "'source' takes exactly one of inline: and file:.",
                "Keep one of them.",
            );
            return None;
        }
        found.pop()
    }

    fn participant(&mut self, node: &Node) -> Option<Participant> {
        if let Kind::Scalar { value, .. } = &node.kind {
            return Some(Participant {
                text: value.clone(),
                ..Participant::default()
            });
        }
        let entries = self.entries(node, "a name or a {text, kind, icon, class} mapping")?;
        self.unknown_fields(entries, PARTICIPANT_FIELDS);
        let mut p = Participant::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "text" => p.text = rd.string(&e.value).unwrap_or_default(),
                    "kind" => {
                        p.kind = rd
                            .enumeration(&e.value, &ParticipantKind::ALL)
                            .unwrap_or_default();
                    }
                    "icon" => p.icon = rd.string(&e.value),
                    "class" => p.class = rd.classes(&e.value),
                    _ => {}
                }
            });
        }
        Some(p)
    }

    fn participant_group(&mut self, node: &Node) -> Option<ParticipantGroup> {
        let entries = self.entries(node, "a {text, participants} mapping")?;
        self.unknown_fields(entries, GROUP_FIELDS);
        let mut g = ParticipantGroup::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "text" => g.text = rd.string(&e.value).unwrap_or_default(),
                    "participants" => g.participants = rd.ids(&e.value),
                    _ => {}
                }
            });
        }
        Some(g)
    }

    /// An id, or a list of them.
    fn ids(&mut self, node: &Node) -> Vec<Id> {
        let one = |rd: &mut Self, n: &Node| {
            let text = rd.string(n)?;
            match Id::parse(&text) {
                Ok(id) => Some(id),
                Err(d) => {
                    rd.push(d, n.span);
                    None
                }
            }
        };
        match &node.kind {
            Kind::Seq { items, .. } => items
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    self.at(i.to_string(), |rd| {
                        rd.record(n.span, n.span);
                        one(rd, n)
                    })
                })
                .collect(),
            _ => one(self, node).into_iter().collect(),
        }
    }

    fn steps(&mut self, node: &Node, depth: usize) -> Vec<Step> {
        if depth > self.limits.depth {
            if let Some(d) = self.limits.check_depth(depth) {
                let loc = self.loc(node.span);
                self.diags.push(d.at(loc));
            }
            return Vec::new();
        }
        let Some(items) = self.items(node, "a list of steps") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, n) in items.iter().enumerate() {
            let step = self.at(i.to_string(), |rd| {
                rd.record(n.span, n.span);
                rd.count_parts(1, n.span)
                    .then(|| rd.step(n, depth))
                    .flatten()
            });
            out.extend(step);
        }
        out
    }

    /// One step: its kind is told by the key it has.
    fn step(&mut self, node: &Node, depth: usize) -> Option<Step> {
        let entries = self.entries(node, "a step such as {from, to, text}")?;
        let has = |key: &str| entries.iter().any(|e| e.key == key);
        let fields = if has("fragment") {
            FRAGMENT_FIELDS
        } else if has("note") {
            NOTE_FIELDS
        } else if has("ref") {
            REF_FIELDS
        } else if has("divider") {
            DIVIDER_FIELDS
        } else if has("delay") {
            DELAY_FIELDS
        } else {
            MESSAGE_FIELDS
        };
        self.unknown_fields(entries, fields);
        let mut found = StepParts::default();
        for e in entries {
            if !fields.contains(&e.key.as_str()) {
                continue;
            }
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.step_key(&mut found, &e.key, &e.value, depth);
            });
        }
        if has("fragment") {
            return self.fragment(node, found);
        }
        if has("note") {
            return self.note(node, found);
        }
        if has("ref") {
            if found.over.is_empty() {
                self.err(
                    code::SCHEMA_MISSING_PROPERTY,
                    node.span,
                    "A ref needs 'over'.",
                    "Add over: with the participants it covers.",
                );
                return None;
            }
            return Some(Step::Ref(Reference {
                name: found.reference?,
                over: found.over,
                class: found.message.class,
            }));
        }
        if has("divider") {
            return Some(Step::Divider {
                divider: found.divider?,
            });
        }
        if has("delay") {
            return Some(Step::Delay {
                delay: found.delay?,
            });
        }
        if found.message.from.is_none() && found.message.to.is_none() {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                node.span,
                "A step needs 'from' or 'to', or else 'fragment', 'note', 'ref', 'divider' or 'delay'.",
                "Add from: and to: with participant ids.",
            );
            return None;
        }
        Some(Step::Message(found.message))
    }

    fn step_key(&mut self, found: &mut StepParts, key: &str, v: &Node, depth: usize) {
        let m = &mut found.message;
        match key {
            "from" => m.from = self.ids(v).pop(),
            "to" => m.to = self.ids(v).pop(),
            "text" => m.text = self.string(v).unwrap_or_default(),
            "type" => m.kind = self.enumeration(v, &MessageKind::ALL).unwrap_or_default(),
            "activate" => m.activate = self.boolean(v).unwrap_or(false),
            "deactivate" => m.deactivate = self.boolean(v).unwrap_or(false),
            "create" => m.create = self.boolean(v).unwrap_or(false),
            "destroy" => m.destroy = self.boolean(v).unwrap_or(false),
            "class" => m.class = self.classes(v),
            "fragment" => found.fragment = self.enumeration(v, &FragmentKind::ALL),
            "steps" => found.steps = self.steps(v, depth + 1),
            "else" => found.branches = self.branches(v, depth + 1),
            "note" => found.note = self.string(v),
            "ref" => found.reference = self.string(v),
            "divider" => found.divider = self.string(v),
            "delay" => found.delay = self.string(v),
            "over" => found.over = self.ids(v),
            "left-of" => found.left = self.ids(v),
            "right-of" => found.right = self.ids(v),
            _ => {}
        }
    }

    fn fragment(&mut self, node: &Node, found: StepParts) -> Option<Step> {
        let kind = found.fragment?;
        if !found.branches.is_empty() && !kind.has_branches() {
            self.err(
                code::SCHEMA_UNKNOWN_PROPERTY,
                node.span,
                format!("A '{}' fragment has no 'else'.", kind.as_str()),
                "Only alt, par and critical take else.",
            );
        }
        Some(Step::Fragment(Fragment {
            fragment: kind,
            text: found.message.text,
            steps: found.steps,
            branches: found.branches,
            class: found.message.class,
        }))
    }

    fn note(&mut self, node: &Node, mut found: StepParts) -> Option<Step> {
        let places = [&found.over, &found.left, &found.right];
        if places.iter().filter(|p| !p.is_empty()).count() != 1 {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                node.span,
                "A note needs exactly one of 'over', 'left-of' and 'right-of'.",
                "Add over: with a participant id.",
            );
            return None;
        }
        let place = if let Some(id) = found.left.pop() {
            NotePlace::LeftOf(id)
        } else if let Some(id) = found.right.pop() {
            NotePlace::RightOf(id)
        } else {
            NotePlace::Over(found.over)
        };
        Some(Step::Note(Note {
            note: found.note?,
            place,
            class: found.message.class,
        }))
    }

    fn branches(&mut self, node: &Node, depth: usize) -> Vec<Branch> {
        let Some(items) = self.items(node, "a list of {text, steps} branches") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, n) in items.iter().enumerate() {
            let branch = self.at(i.to_string(), |rd| {
                rd.record(n.span, n.span);
                let entries = rd.entries(n, "a {text, steps} mapping")?;
                rd.unknown_fields(entries, BRANCH_FIELDS);
                let mut b = Branch::default();
                for e in entries {
                    rd.at(e.key.clone(), |rd| {
                        rd.record(e.key_span, e.value.span);
                        match e.key.as_str() {
                            "text" => b.text = rd.string(&e.value).unwrap_or_default(),
                            "steps" => b.steps = rd.steps(&e.value, depth),
                            _ => {}
                        }
                    });
                }
                Some(b)
            });
            out.extend(branch);
        }
        out
    }

    fn column(&mut self, node: &Node) -> Option<Column> {
        if let Kind::Scalar { value, .. } = &node.kind {
            return Some(Column {
                header: value.clone(),
                ..Column::default()
            });
        }
        let entries = self.entries(node, "header text or a {header, width, align} mapping")?;
        self.unknown_fields(entries, COLUMN_FIELDS);
        let mut c = Column::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "header" => c.header = rd.string(&e.value).unwrap_or_default(),
                    "width" => c.width = rd.column_width(&e.value),
                    "align" => {
                        let table: Vec<(&str, ColumnAlign)> =
                            ColumnAlign::ALL.iter().map(|a| (a.as_str(), *a)).collect();
                        c.align = rd.enumeration(&e.value, &table);
                    }
                    _ => {}
                }
            });
        }
        Some(c)
    }

    fn column_width(&mut self, node: &Node) -> Option<ColumnWidth> {
        match self.text(node)? {
            "fit" => Some(ColumnWidth::Fit),
            "fill" => Some(ColumnWidth::Fill),
            _ => {
                let length = self.length(node)?;
                if matches!(&length, Length::Fixed(n) if n.thousandths() <= 0) {
                    self.err(
                        code::SCHEMA_BAD_VALUE,
                        node.span,
                        "A column width must be greater than 0.",
                        "Use a positive length, fit, or fill.",
                    );
                    return None;
                }
                Some(ColumnWidth::Fixed(length))
            }
        }
    }

    fn cell(&mut self, node: &Node) -> Option<Cell> {
        if let Kind::Scalar { value, .. } = &node.kind {
            return Some(Cell {
                part: Part::plain(value.clone()),
                badge: None,
            });
        }
        let entries = self.entries(node, "cell text or a {text, badge, class, style} mapping")?;
        self.unknown_fields(entries, CELL_FIELDS);
        let mut cell = Cell {
            part: Part::plain(""),
            badge: None,
        };
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "text" => cell.part.text = rd.string(&e.value).unwrap_or_default(),
                    "badge" => {
                        cell.badge = rd.string(&e.value).filter(|s| !s.is_empty());
                    }
                    "class" => cell.part.class = rd.classes(&e.value),
                    "style" => cell.part.style = Some(rd.style(&e.value)),
                    _ => {}
                }
            });
        }
        Some(cell)
    }

    fn row_style(&mut self, node: &Node) -> Option<RowStyle> {
        let entries = self.entries(node, "a {class, style} mapping")?;
        self.unknown_fields(entries, ROW_STYLE_FIELDS);
        let mut out = RowStyle::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "class" => out.class = rd.classes(&e.value),
                    "style" => out.style = Some(rd.style(&e.value)),
                    _ => {}
                }
            });
        }
        Some(out)
    }

    fn attribute(&mut self, node: &Node) -> Option<Attribute> {
        if !self.count_parts(1, node.span) {
            return None;
        }
        if let Kind::Scalar { value, .. } = &node.kind {
            return Some(Attribute {
                data_type: value.clone(),
                ..Attribute::default()
            });
        }
        let entries = self.entries(node, "a type or a {type, key, ...} mapping")?;
        self.unknown_fields(entries, ATTRIBUTE_FIELDS);
        let mut a = Attribute::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "type" => a.data_type = rd.string(&e.value).unwrap_or_default(),
                    "key" => a.key = rd.keys(&e.value),
                    "nullable" => a.nullable = rd.boolean(&e.value).unwrap_or(false),
                    "references" => a.references = rd.string(&e.value),
                    "class" => a.class = rd.classes(&e.value),
                    "style" => a.style = Some(rd.style(&e.value)),
                    _ => {}
                }
            });
        }
        if !entries.iter().any(|e| e.key == "type") {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                node.span,
                "An entity column needs 'type'.",
                "Add type: with the data type, for example uuid.",
            );
        }
        Some(a)
    }

    fn keys(&mut self, node: &Node) -> Vec<Key> {
        let table: Vec<(&str, Key)> = Key::ALL.iter().map(|k| (k.as_str(), *k)).collect();
        let mut out = match &node.kind {
            Kind::Seq { items, .. } => items
                .iter()
                .filter_map(|n| self.enumeration(n, &table))
                .collect(),
            _ => self
                .enumeration(node, &table)
                .into_iter()
                .collect::<Vec<_>>(),
        };
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Reads a `badge` (or, later, `text`) value: a string, or a map from position to a string or a
    /// `{text, class, style}` mapping. Positions are checked against `shape`.
    fn parts(&mut self, node: &Node, shape: Shape, kind: PartKind) -> Option<PartMap> {
        let valid = kind.positions(shape);
        match &node.kind {
            Kind::Scalar { value, .. } => {
                // A plain `text: ""` stays valid, as it always was (FR-005 exception).
                let part = if kind == PartKind::Text && value.is_empty() {
                    Part::plain("")
                } else {
                    self.part_text(node, value, kind)?
                };
                let at = kind.default_position();
                if !valid.contains(&at) {
                    self.unsupported_position(node.span, at.as_str(), shape, kind);
                    return None;
                }
                Some(PartMap(BTreeMap::from([(at, part)])))
            }
            Kind::Map(entries) => {
                if entries.is_empty() {
                    self.err(
                        code::SCHEMA_BAD_VALUE,
                        node.span,
                        format!("The {} map is empty.", kind.noun()),
                        format!(
                            "Give at least one position, or write a string: {}.",
                            kind.example()
                        ),
                    );
                    return None;
                }
                let mut out = BTreeMap::new();
                let mut ok = true;
                for e in entries {
                    let Some(pos) = Position::ALL.iter().find(|p| p.as_str() == e.key) else {
                        self.at(e.key.clone(), |rd| rd.bad_position(e.key_span, &e.key));
                        ok = false;
                        continue;
                    };
                    if !valid.contains(pos) {
                        self.at(e.key.clone(), |rd| {
                            rd.unsupported_position(e.key_span, pos.as_str(), shape, kind);
                        });
                        ok = false;
                        continue;
                    }
                    let part = self.at(e.key.clone(), |rd| {
                        rd.record(e.key_span, e.value.span);
                        rd.part(&e.value, kind)
                    });
                    match part {
                        Some(p) => {
                            out.insert(*pos, p);
                        }
                        None => ok = false,
                    }
                }
                (ok && !out.is_empty()).then_some(PartMap(out))
            }
            _ => {
                self.wrong_type(
                    node,
                    &format!("a string or a map from position to {}", kind.noun()),
                );
                None
            }
        }
    }

    fn part(&mut self, node: &Node, kind: PartKind) -> Option<Part> {
        match &node.kind {
            Kind::Scalar { value, .. } => self.part_text(node, value, kind),
            Kind::Map(entries) => {
                self.unknown_fields(entries, PART_FIELDS);
                let mut text = None;
                let mut class = Vec::new();
                let mut style = None;
                for e in entries {
                    self.at(e.key.clone(), |rd| match e.key.as_str() {
                        "text" => {
                            text = rd
                                .text(&e.value)
                                .and_then(|t| rd.part_text(&e.value, t, kind));
                        }
                        "class" => class = rd.classes(&e.value),
                        "style" => style = rd.part_style(&e.value, kind),
                        _ => {}
                    });
                }
                let Some(text) = text else {
                    if !entries.iter().any(|e| e.key == "text") {
                        self.err(
                            code::SCHEMA_MISSING_PROPERTY,
                            node.span,
                            format!("A {} needs 'text'.", kind.noun()),
                            "Add text: with the content to show.",
                        );
                    }
                    return None;
                };
                Some(Part {
                    text: text.text,
                    class,
                    style,
                })
            }
            _ => {
                self.wrong_type(node, "a string or a {text, class, style} mapping");
                None
            }
        }
    }

    fn part_text(&mut self, node: &Node, value: &str, kind: PartKind) -> Option<Part> {
        if value.is_empty() {
            self.err(
                code::SCHEMA_BAD_VALUE,
                node.span,
                format!("The {} text is empty.", kind.noun()),
                "Write the text to show, or remove the entry.",
            );
            return None;
        }
        if kind == PartKind::Badge && value.contains('\n') {
            self.err(
                code::SCHEMA_BAD_VALUE,
                node.span,
                "A badge is one line; its text has a line break.",
                "Shorten the badge text to one line.",
            );
            return None;
        }
        Some(Part::plain(value))
    }

    fn part_style(&mut self, node: &Node, kind: PartKind) -> Option<Style> {
        let style = self.style(node);
        let allowed = kind.style_properties();
        let Kind::Map(entries) = &node.kind else {
            return Some(style);
        };
        let mut ok = true;
        for e in entries {
            if !allowed.contains(&e.key.as_str()) {
                self.at(e.key.clone(), |rd| {
                    rd.err(
                        code::SCHEMA_UNSUPPORTED_PROPERTY,
                        e.key_span,
                        format!(
                            "A {} does not accept the style property '{}'.",
                            kind.noun(),
                            e.key
                        ),
                        format!("A {} style accepts: {}.", kind.noun(), allowed.join(", ")),
                    );
                });
                ok = false;
            }
        }
        ok.then_some(style)
    }

    fn bad_position(&mut self, span: Span, key: &str) {
        let names: Vec<&str> = Position::ALL.iter().map(|p| p.as_str()).collect();
        let mut hint = format!("Valid positions: {}.", names.join(", "));
        if matches!(key, "start" | "end") || key.starts_with("start") || key.starts_with("end") {
            hint = format!("start and end are for the element 'anchor', not for positions. {hint}");
        } else if let Some(n) = nearest(names.iter().copied(), key) {
            hint = format!("Did you mean '{n}'? {hint}");
        }
        self.err(
            code::SCHEMA_BAD_ENUM,
            span,
            format!("'{key}' is not a position."),
            hint,
        );
    }

    fn unsupported_position(&mut self, span: Span, name: &str, shape: Shape, kind: PartKind) {
        let list: Vec<&str> = kind.positions(shape).iter().map(|p| p.as_str()).collect();
        self.err(
            code::SCHEMA_UNSUPPORTED_POSITION,
            span,
            format!(
                "A {} cannot be at '{name}' on a {}.",
                kind.noun(),
                shape.as_str()
            ),
            format!("A {} takes: {}.", shape.as_str(), list.join(", ")),
        );
    }

    fn boolean(&mut self, node: &Node) -> Option<bool> {
        match self.text(node)? {
            "true" => Some(true),
            "false" => Some(false),
            other => {
                self.err(
                    code::SCHEMA_WRONG_TYPE,
                    node.span,
                    format!("Expected true or false, found '{other}'."),
                    "Write true or false.",
                );
                None
            }
        }
    }

    fn slots(&mut self, node: &Node) -> BTreeMap<String, Slot> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping of slot name to content") else {
            return out;
        };
        for e in entries {
            let slot = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match &e.value.kind {
                    Kind::Scalar { value, .. } => Some(Slot::Text(value.clone())),
                    Kind::Map(_) => {
                        rd.element_total += 1;
                        if let Some(d) = rd.limits.check_elements(rd.element_total) {
                            let loc = rd.loc(e.value.span);
                            rd.diags.push(d.at(loc));
                            return None;
                        }
                        rd.in_slot = true;
                        let el = rd.element(&e.value);
                        rd.in_slot = false;
                        el.map(|el| Slot::Element(Box::new(el)))
                    }
                    _ => {
                        rd.wrong_type(&e.value, "text or an element mapping");
                        None
                    }
                }
            });
            if let Some(slot) = slot {
                out.insert(e.key.clone(), slot);
            }
        }
        out
    }

    fn layout(&mut self, node: &Node) -> Option<Layout> {
        let entries = self.entries(node, "a layout mapping with a 'mode'")?;
        self.unknown_fields(entries, LAYOUT_FIELDS);
        let mode_table: Vec<(&str, LayoutMode)> =
            LayoutMode::ALL.iter().map(|m| (m.as_str(), *m)).collect();
        let mode = self.required(entries, "mode", node.span, |rd, n| {
            rd.enumeration(n, &mode_table)
        });
        let mut l = Layout::new(mode.unwrap_or(LayoutMode::None));
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                let v = &e.value;
                match e.key.as_str() {
                    "direction" => {
                        let t: Vec<(&str, Direction)> =
                            Direction::ALL.iter().map(|d| (d.as_str(), *d)).collect();
                        l.direction = rd.enumeration(v, &t);
                    }
                    "gap" => l.gap = rd.length(v),
                    "align" => {
                        let t: Vec<(&str, Align)> =
                            Align::ALL.iter().map(|a| (a.as_str(), *a)).collect();
                        l.align = rd.enumeration(v, &t);
                    }
                    "justify" => {
                        let t: Vec<(&str, Justify)> =
                            Justify::ALL.iter().map(|j| (j.as_str(), *j)).collect();
                        l.justify = rd.enumeration(v, &t);
                    }
                    "columns" => l.columns = rd.integer(v),
                    "wrap" => l.wrap = rd.boolean(v),
                    _ => {}
                }
            });
        }
        mode.map(|_| l)
    }

    fn connectors(&mut self, node: &Node) -> BTreeMap<Id, Connector> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping of id to connector") else {
            return out;
        };
        if let Some(d) = self.limits.check_connectors(entries.len()) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return out;
        }
        for e in entries {
            let Some(id) = self.at(e.key.clone(), |rd| rd.id_key(e)) else {
                continue;
            };
            let c = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.connector(&e.value)
            });
            match c {
                Some(c) => {
                    out.insert(id, c);
                }
                None => {
                    self.skipped.insert(id);
                }
            }
        }
        out
    }

    fn callouts(&mut self, node: &Node) -> BTreeMap<Id, Callout> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping of id to callout") else {
            return out;
        };
        if let Some(d) = self.limits.check_elements(entries.len()) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return out;
        }
        for e in entries {
            let Some(id) = self.at(e.key.clone(), |rd| rd.id_key(e)) else {
                continue;
            };
            let c = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.callout(&e.value)
            });
            match c {
                Some(c) => {
                    out.insert(id, c);
                }
                None => {
                    self.skipped.insert(id);
                }
            }
        }
        out
    }

    fn markers(&mut self, node: &Node) -> BTreeMap<Id, NoteMarker> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping of id to marker") else {
            return out;
        };
        if let Some(d) = self.limits.check_elements(entries.len()) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return out;
        }
        for e in entries {
            let Some(id) = self.at(e.key.clone(), |rd| rd.id_key(e)) else {
                continue;
            };
            let c = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.note_marker(&e.value)
            });
            match c {
                Some(c) => {
                    out.insert(id, c);
                }
                None => {
                    self.skipped.insert(id);
                }
            }
        }
        out
    }

    fn note_marker(&mut self, node: &Node) -> Option<NoteMarker> {
        let entries = self.entries(node, "a marker mapping")?;
        self.unknown_fields(entries, MARKER_FIELDS);
        let label = self.required(entries, "label", node.span, Self::string);
        let target = self.required(entries, "target", node.span, Self::callout_target);
        let mut m = NoteMarker {
            label: label?,
            class: Vec::new(),
            description: None,
            target: target?,
            style: None,
        };
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| match e.key.as_str() {
                "class" => {
                    rd.record(e.key_span, v.span);
                    m.class = rd.classes(v);
                }
                "description" => {
                    rd.record(e.key_span, v.span);
                    m.description = rd.string(v);
                }
                "style" => {
                    rd.record(e.key_span, v.span);
                    m.style = Some(rd.style(v));
                }
                _ => {}
            });
        }
        Some(m)
    }

    fn legend(&mut self, node: &Node) -> Option<Legend> {
        let entries = self.entries(node, "a legend mapping")?;
        self.unknown_fields(entries, LEGEND_FIELDS);
        let mut l = Legend {
            title: self.required(entries, "title", node.span, Self::string)?,
            at: None,
            class: Vec::new(),
            style: None,
        };
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| match e.key.as_str() {
                "at" => {
                    rd.record(e.key_span, v.span);
                    l.at = rd.position(v);
                }
                "class" => {
                    rd.record(e.key_span, v.span);
                    l.class = rd.classes(v);
                }
                "style" => {
                    rd.record(e.key_span, v.span);
                    l.style = Some(rd.style(v));
                }
                _ => {}
            });
        }
        Some(l)
    }

    fn callout_target(&mut self, node: &Node) -> Option<CalloutTarget> {
        if matches!(node.kind, Kind::Scalar { .. }) {
            self.reference(node).map(CalloutTarget::Ref)
        } else {
            self.position(node).map(CalloutTarget::Point)
        }
    }

    fn callout(&mut self, node: &Node) -> Option<Callout> {
        let entries = self.entries(node, "a callout mapping")?;
        self.unknown_fields(entries, CALLOUT_FIELDS);
        let text = self.required(entries, "text", node.span, Self::string)?;
        let mut c = Callout {
            text,
            marker: None,
            class: Vec::new(),
            description: None,
            target: None,
            at: None,
            style: None,
        };
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| {
                if e.key == "text" {
                    return;
                }
                rd.record(e.key_span, v.span);
                match e.key.as_str() {
                    "class" => c.class = rd.classes(v),
                    "description" => c.description = rd.string(v),
                    "marker" => c.marker = rd.string(v),
                    "target" => c.target = rd.callout_target(v),
                    "at" => c.at = rd.position(v),
                    "style" => c.style = Some(rd.style(v)),
                    _ => {}
                }
            });
        }
        if !entries
            .iter()
            .any(|e| matches!(e.key.as_str(), "target" | "at" | "marker"))
        {
            self.err(
                code::SCHEMA_MISSING_PROPERTY,
                node.span,
                "A callout needs a target, a position, or both.",
                "Add 'target:' (it is then placed automatically) or 'at: [x, y]'.",
            );
            return None;
        }
        Some(c)
    }

    /// An `[x, y]` of numbers and relative references, in diagram space.
    fn position(&mut self, node: &Node) -> Option<[Value; 2]> {
        let pair = self.value_pair(node, ValueCtx::element_position())?;
        if pair
            .iter()
            .all(|v| matches!(v, Value::Fixed(_) | Value::Relative { .. }))
        {
            return Some(pair);
        }
        self.err(
            code::VALUE_BAD_FORM,
            node.span,
            "A callout position takes numbers or relative references.",
            "Write a number, or a reference such as web.right + 16.",
        );
        None
    }

    fn reference(&mut self, node: &Node) -> Option<Ref> {
        let text = self.text(node)?;
        match Ref::parse(text) {
            Ok(r) => Some(r),
            Err(d) => {
                self.push(d, node.span);
                None
            }
        }
    }

    fn connector(&mut self, node: &Node) -> Option<Connector> {
        let entries = self.entries(node, "a connector mapping")?;
        self.unknown_fields(entries, CONNECTOR_FIELDS);
        let from = self.required(entries, "from", node.span, Self::reference);
        let to = self.required(entries, "to", node.span, Self::reference);
        let (from, to) = (from?, to?);
        let mut c = Connector::new(from, to);
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| {
                if matches!(e.key.as_str(), "from" | "to") {
                    return;
                }
                rd.record(e.key_span, v.span);
                match e.key.as_str() {
                    "class" => c.class = rd.classes(v),
                    "name" => c.name = rd.string(v),
                    "description" => c.description = rd.string(v),
                    "labels" => c.labels = rd.labels(v),
                    "route" => c.route = rd.route(v),
                    "ends" => c.ends = rd.ends(v),
                    "cardinality" => c.cardinality = rd.cardinality(v),
                    "jumps" => {
                        let t: Vec<(&str, Jumps)> =
                            Jumps::ALL.iter().map(|j| (j.as_str(), *j)).collect();
                        c.jumps = rd.enumeration(v, &t);
                    }
                    "meta" => c.meta = rd.scalar_map(v),
                    "style" => c.style = Some(rd.style(v)),
                    _ => {}
                }
            });
        }
        Some(c)
    }

    fn route(&mut self, node: &Node) -> Option<Route> {
        let entries = self.entries(node, "a route mapping")?;
        self.unknown_fields(entries, ROUTE_FIELDS);
        let mut r = Route::default();
        let sides: Vec<(&str, Side)> = Side::ALL.iter().map(|s| (s.as_str(), *s)).collect();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                let v = &e.value;
                match e.key.as_str() {
                    "style" => {
                        let t: Vec<(&str, RouteStyle)> =
                            RouteStyle::ALL.iter().map(|s| (s.as_str(), *s)).collect();
                        r.style = rd.enumeration(v, &t).unwrap_or_default();
                    }
                    "exit" => r.exit = rd.enumeration(v, &sides),
                    "enter" => r.enter = rd.enumeration(v, &sides),
                    "via" => r.via = rd.waypoints(v),
                    "segments" => r.segments = rd.segments(v),
                    _ => {}
                }
            });
        }
        Some(r)
    }

    fn waypoints(&mut self, node: &Node) -> Vec<[Value; 2]> {
        let Some(items) = self.items(node, "a list of [x, y] waypoints") else {
            return Vec::new();
        };
        if let Some(d) = self.limits.check_waypoints(items.len()) {
            let loc = self.loc(node.span);
            self.diags.push(d.at(loc));
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let p = self.at(i.to_string(), |rd| {
                rd.record(item.span, item.span);
                rd.value_pair(item, ValueCtx::connector())
            });
            out.extend(p);
        }
        out
    }

    fn segments(&mut self, node: &Node) -> BTreeMap<u32, Value> {
        let mut out = BTreeMap::new();
        let Some(entries) = self.entries(node, "a mapping of segment index to value") else {
            return out;
        };
        for e in entries {
            let v = self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                rd.value(&e.value, ValueCtx::connector())
            });
            if let Ok(i) = e.key.parse::<u32>() {
                if let Some(v) = v {
                    out.insert(i, v);
                }
            } else {
                let loc = self.at(e.key.clone(), |rd| rd.loc(e.key_span));
                self.diags.push(
                    Diagnostic::coded(
                        code::ROUTE_BAD_SEGMENT,
                        format!("'{}' is not a segment index.", e.key),
                    )
                    .with_hint("Segment indices are whole numbers starting at 0.")
                    .at(loc),
                );
            }
        }
        out
    }

    fn cardinality(&mut self, node: &Node) -> Option<Cardinalities> {
        let entries = self.entries(node, "a cardinality mapping with 'from' and/or 'to'")?;
        self.unknown_fields(entries, CARDINALITY_FIELDS);
        let mut out = Cardinalities::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                match e.key.as_str() {
                    "from" => out.from = rd.cardinality_value(&e.value),
                    "to" => out.to = rd.cardinality_value(&e.value),
                    "notation" => {
                        let table: Vec<(&str, Notation)> =
                            Notation::ALL.iter().map(|n| (n.as_str(), *n)).collect();
                        out.notation = rd.enumeration(&e.value, &table);
                    }
                    _ => {}
                }
            });
        }
        Some(out)
    }

    fn cardinality_value(&mut self, node: &Node) -> Option<Cardinality> {
        let text = self.text(node)?;
        let found = Cardinality::ALL.into_iter().find(|c| c.as_str() == text);
        if found.is_none() {
            let names: Vec<&str> = Cardinality::ALL.iter().map(|c| c.as_str()).collect();
            let hint = nearest(names.iter().copied(), text).map_or_else(
                || format!("Valid values: {}.", names.join(", ")),
                |n| format!("Did you mean '{n}'?"),
            );
            self.err(
                code::ERD_BAD_CARDINALITY,
                node.span,
                format!("'{text}' is not a cardinality."),
                hint,
            );
        }
        found
    }

    fn ends(&mut self, node: &Node) -> Option<Ends> {
        let entries = self.entries(node, "an ends mapping with 'from' and/or 'to'")?;
        self.unknown_fields(entries, ENDS_FIELDS);
        let mut ends = Ends::default();
        for e in entries {
            self.at(e.key.clone(), |rd| {
                rd.record(e.key_span, e.value.span);
                let marker = rd.marker(&e.value);
                match e.key.as_str() {
                    "from" => ends.from = marker,
                    "to" => ends.to = marker,
                    _ => {}
                }
            });
        }
        Some(ends)
    }

    fn marker(&mut self, node: &Node) -> Option<Marker> {
        let text = self.text(node)?;
        if let Some(m) = Marker::ALL.iter().find(|m| m.as_str() == text) {
            return Some(*m);
        }
        let hint = if text.starts_with("crowfoot")
            || matches!(text, "one" | "many" | "zero-one" | "zero-many")
        {
            "Use cardinality: with from/to of zero-or-one, exactly-one, zero-or-many or one-or-many."
                .to_string()
        } else {
            nearest(Marker::ALL.iter().map(|m| m.as_str()), text).map_or_else(
                || {
                    format!(
                        "Valid markers: {}.",
                        Marker::ALL
                            .iter()
                            .map(|m| m.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                },
                |n| format!("Did you mean '{n}'?"),
            )
        };
        self.err(
            code::SCHEMA_BAD_ENUM,
            node.span,
            format!("'{text}' is not a valid end marker."),
            hint,
        );
        None
    }

    fn labels(&mut self, node: &Node) -> Vec<Label> {
        let Some(items) = self.items(node, "a list of labels") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let l = self.at(i.to_string(), |rd| {
                rd.record(item.span, item.span);
                rd.label(item)
            });
            out.extend(l);
        }
        out
    }

    fn label_pos(&mut self, node: &Node) -> Option<LabelPos> {
        let text = self.text(node)?;
        match text {
            "start" => return Some(LabelPos::Start),
            "mid" => return Some(LabelPos::Mid),
            "end" => return Some(LabelPos::End),
            _ => {}
        }
        match Num::parse(text) {
            Ok(n) if (0..=1000).contains(&n.thousandths()) => Some(LabelPos::Fraction(n)),
            Ok(_) => {
                self.err(
                    code::SCHEMA_BAD_VALUE,
                    node.span,
                    format!("Label position {text} is outside 0 to 1."),
                    "Use start, mid, end, or a fraction between 0 and 1.",
                );
                None
            }
            Err(_) => {
                self.err(
                    code::SCHEMA_BAD_ENUM,
                    node.span,
                    format!("'{text}' is not a label position."),
                    "Use start, mid, end, or a fraction such as \"0.35\".",
                );
                None
            }
        }
    }

    fn label(&mut self, node: &Node) -> Option<Label> {
        let entries = self.entries(node, "a label mapping with 'text'")?;
        self.unknown_fields(entries, LABEL_FIELDS);
        let text = self.required(entries, "text", node.span, Self::string)?;
        let mut l = Label {
            text,
            at: LabelPos::Mid,
            offset: None,
            align: LabelAlign::Center,
        };
        for e in entries {
            let v = &e.value;
            self.at(e.key.clone(), |rd| {
                if e.key == "text" {
                    return;
                }
                rd.record(e.key_span, v.span);
                match e.key.as_str() {
                    "at" => l.at = rd.label_pos(v).unwrap_or(l.at),
                    "offset" => l.offset = rd.pair(v, Self::length),
                    "align" => {
                        let table = [
                            ("start", LabelAlign::Start),
                            ("center", LabelAlign::Center),
                            ("end", LabelAlign::End),
                        ];
                        l.align = rd.enumeration(v, &table).unwrap_or(l.align);
                    }
                    _ => {}
                }
            });
        }
        Some(l)
    }
}

/// Collects the ids defined in a model, for reference checks.
#[must_use]
pub fn defined_ids(d: &Diagram) -> BTreeSet<&Id> {
    d.elements
        .keys()
        .chain(d.connectors.keys())
        .chain(d.callouts.keys())
        .chain(d.markers.keys())
        .collect()
}
