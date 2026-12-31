//! The diagram root and header.

use indexmap::IndexMap;
use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Serialize, Serializer};

use crate::model::callout::{Callout, Legend, NoteMarker};
use crate::model::connector::Connector;
use crate::model::container::Slot;
use crate::model::element::{Body, Element};
use crate::model::id::Id;
use crate::model::theme::{Rule, Scalar};
use crate::value::Num;

/// The format version this build reads and writes (major, minor).
pub const FORMAT_VERSION: (u32, u32) = (0, 1);

/// Canvas size: content bounds plus the canvas margin, or a fixed width and height.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CanvasSize {
    /// Derived from the content (default).
    #[default]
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

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_auto(s: &CanvasSize) -> bool {
    *s == CanvasSize::Auto
}

/// Canvas settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Canvas {
    /// Canvas size (default `auto`).
    #[serde(default, skip_serializing_if = "is_auto")]
    pub size: CanvasSize,
    /// Background color, or `transparent`.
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub theme: Vec<String>,
    /// Diagram-level token overrides.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tokens: BTreeMap<String, Scalar>,
    /// Diagram-level stylesheet (cascade layer 2), in source order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<Rule>,
    /// Canvas settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Canvas>,
    /// Root-space elements, keyed by id, in authored order (the order of an auto-layout).
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub elements: IndexMap<Id, Element>,
    /// Connectors, keyed by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub connectors: BTreeMap<Id, Connector>,
    /// Callouts, keyed by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub callouts: BTreeMap<Id, Callout>,
    /// Extra numbered markers, keyed by id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub markers: BTreeMap<Id, NoteMarker>,
    /// The list of numbered notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legend: Option<Legend>,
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
            elements: IndexMap::new(),
            connectors: BTreeMap::new(),
            callouts: BTreeMap::new(),
            markers: BTreeMap::new(),
            legend: None,
        }
    }
}

impl Diagram {
    /// Every element, nested ones included, parents before children, in deterministic order.
    #[must_use]
    pub fn walk_elements(&self) -> Vec<crate::model::element::Found<'_>> {
        let mut out = Vec::new();
        for (id, e) in &self.elements {
            e.walk(
                Some(id),
                &format!("elements.{id}"),
                &mut Vec::new(),
                &mut out,
            );
        }
        out
    }

    /// Puts non-semantic orderings and spellings into canonical form: classes sorted and de-duplicated,
    /// labels sorted by (position, text), empty inline styles and a default canvas removed.
    ///
    /// The reader applies this, so a model read from any spelling equals the model read from its canonical text.
    pub fn normalize(&mut self) {
        for rule in &mut self.styles {
            lower_hex_style(&mut rule.set);
        }
        for v in self.tokens.values_mut() {
            lower_hex(v);
        }
        for el in self.elements.values_mut() {
            normalize_element(el);
        }
        for c in self.connectors.values_mut() {
            normalize_classes(&mut c.class);
            c.labels
                .sort_by(|a, b| (a.at.thousandths(), &a.text).cmp(&(b.at.thousandths(), &b.text)));
            if let Some(st) = &mut c.style {
                lower_hex_style(st);
            }
            drop_empty_style(&mut c.style);
        }
        for c in self.callouts.values_mut() {
            normalize_classes(&mut c.class);
            if let Some(st) = &mut c.style {
                lower_hex_style(st);
            }
            drop_empty_style(&mut c.style);
        }
        for m in self.markers.values_mut() {
            normalize_classes(&mut m.class);
            if let Some(st) = &mut m.style {
                lower_hex_style(st);
            }
            drop_empty_style(&mut m.style);
        }
        if let Some(l) = &mut self.legend {
            normalize_classes(&mut l.class);
            if let Some(st) = &mut l.style {
                lower_hex_style(st);
            }
            drop_empty_style(&mut l.style);
        }
        if self
            .canvas
            .as_ref()
            .is_some_and(|c| *c == Canvas::default())
        {
            self.canvas = None;
        }
    }
}

/// Hex colors are canonically lower-case.
pub(crate) fn lower_hex(v: &mut Scalar) {
    match v {
        Scalar::Text(t) if crate::theme::style::is_hex_color(t) => *t = t.to_ascii_lowercase(),
        Scalar::List(items) => items.iter_mut().for_each(lower_hex),
        _ => {}
    }
}

fn lower_hex_style(s: &mut crate::model::theme::Style) {
    s.0.values_mut().for_each(lower_hex);
}

fn normalize_element(el: &mut Element) {
    normalize_classes(&mut el.class);
    if let Some(st) = &mut el.style {
        lower_hex_style(st);
    }
    drop_empty_style(&mut el.style);
    match &mut el.body {
        Body::Table(t) => {
            for cell in t.rows.values_mut().flat_map(|r| r.values_mut()) {
                normalize_part(&mut cell.part.class, &mut cell.part.style);
            }
            for r in t.row_styles.values_mut() {
                normalize_part(&mut r.class, &mut r.style);
            }
        }
        Body::Entity(e) => {
            for a in e.columns.values_mut() {
                normalize_part(&mut a.class, &mut a.style);
            }
        }
        _ => {}
    }
    if let Body::Container(c) = &mut el.body {
        for r in &mut c.styles {
            lower_hex_style(&mut r.set);
        }
        for slot in c.slots.values_mut() {
            if let Slot::Element(e) = slot {
                normalize_element(e);
            }
        }
        c.children.values_mut().for_each(normalize_element);
    }
}

fn normalize_part(class: &mut Vec<String>, style: &mut Option<crate::model::theme::Style>) {
    normalize_classes(class);
    if let Some(st) = style {
        lower_hex_style(st);
    }
    drop_empty_style(style);
}

fn normalize_classes(v: &mut Vec<String>) {
    v.sort();
    v.dedup();
}

fn drop_empty_style(s: &mut Option<crate::model::theme::Style>) {
    if s.as_ref().is_some_and(|st| st.0.is_empty()) {
        *s = None;
    }
}

impl Default for Diagram {
    fn default() -> Self {
        Self::new()
    }
}
