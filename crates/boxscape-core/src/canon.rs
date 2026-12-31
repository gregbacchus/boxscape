//! The canonical writer: model to ordered [`Node`] tree to text (contracts/yaml-subset.md, canonical form).
//!
//! Property order is the declared order below, maps keyed by id are sorted ascending (they are `BTreeMap`s),
//! defaults are omitted, and nothing here iterates a hash map (INV-D3).

mod sequence;

use std::collections::BTreeMap;

use crate::Loaded;
use indexmap::IndexMap;

use crate::model::callout::{Callout, CalloutTarget, Legend, NoteMarker};
use crate::model::connector::{Connector, Label, LabelAlign, LabelPos, Route, RouteStyle};
use crate::model::container::{Container, ContainerKind, Layout, Slot};
use crate::model::diagram::{Canvas, CanvasSize, Diagram};
use crate::model::element::{Body, Edges, Element, PartMap, Position, Shape};
use crate::model::id::Id;
use crate::model::table::{Attribute, Cell, Column, ColumnWidth, Entity, Table};
use crate::model::theme::{Rule, Scalar, Style};
use crate::value::{Length, Value};
use crate::yaml::{Entry, Kind, Node, emit};

/// Canonical text for a model, without comments.
#[must_use]
pub fn canonical_text(d: &Diagram) -> String {
    emit(&to_node(d))
}

/// Canonical text for a loaded document, with its comments re-attached to their nodes.
///
/// Returns `None` when the document has errors or could not be interpreted, because writing it would
/// silently drop whatever the reader rejected.
#[must_use]
pub fn canonicalize(l: &Loaded) -> Option<String> {
    if !l.is_valid() {
        return None;
    }
    let mut node = to_node(l.diagram.as_ref()?);
    let table = CommentTable::from_root(&l.root);
    table.attach(&mut node, "");
    node.footer.clone_from(&l.root.footer);
    Some(emit(&node))
}

fn entry(key: &str, value: Node) -> Entry {
    Entry::new(key, value)
}

fn opt_string(out: &mut Vec<Entry>, key: &str, v: Option<&String>) {
    if let Some(s) = v {
        out.push(entry(key, Node::string(s.clone())));
    }
}

fn string_list(items: &[String]) -> Node {
    Node::seq(items.iter().map(|s| Node::string(s.clone())).collect())
}

fn scalar(s: &Scalar) -> Node {
    match s {
        Scalar::Text(t) => Node::string(t.clone()),
        Scalar::Number(n) => Node::raw(n.to_string()),
        Scalar::Bool(b) => Node::raw(b.to_string()),
        Scalar::List(items) => {
            let nodes: Vec<Node> = items.iter().map(scalar).collect();
            let flat = items.iter().all(|i| !matches!(i, Scalar::List(_)));
            if flat && (2..=4).contains(&nodes.len()) {
                Node::flow(nodes)
            } else {
                Node::seq(nodes)
            }
        }
    }
}

fn scalar_map(m: &BTreeMap<String, Scalar>) -> Node {
    Node::map(m.iter().map(|(k, v)| entry(k, scalar(v))).collect())
}

fn style_node(s: &Style) -> Node {
    scalar_map(&s.0)
}

fn rule_node(r: &Rule) -> Node {
    Node::map(vec![
        entry("select", Node::string(r.select.clone())),
        entry("set", style_node(&r.set)),
    ])
}

fn value_node(v: &Value) -> Node {
    match v {
        Value::Fixed(_) | Value::Keyword(_) | Value::Token(_) => Node::raw(v.to_string()),
        Value::Percent(_) | Value::Relative { .. } | Value::EndRelative { .. } => {
            Node::quoted(v.to_string())
        }
    }
}

fn length_node(l: &Length) -> Node {
    Node::raw(l.to_string())
}

fn value_pair(p: &[Value; 2]) -> Node {
    Node::flow(p.iter().map(value_node).collect())
}

fn edges_node(e: &Edges) -> Node {
    match e {
        Edges::All(l) => length_node(l),
        Edges::Each(four) => Node::flow(four.iter().map(length_node).collect()),
    }
}

/// A `text`/`badge` value: the string when it is one plain part at the default position, otherwise
/// a map in reading order whose plain parts are strings.
fn parts_node(p: &PartMap, default: Position) -> Node {
    if let Some(t) = p.only_plain(default) {
        return Node::string(t);
    }
    Node::map(
        p.0.iter()
            .map(|(pos, part)| {
                let value = if part.is_plain() {
                    Node::string(part.text.clone())
                } else {
                    let mut m = vec![entry("text", Node::string(part.text.clone()))];
                    if !part.class.is_empty() {
                        m.push(entry("class", string_list(&part.class)));
                    }
                    if let Some(s) = &part.style {
                        m.push(entry("style", style_node(s)));
                    }
                    Node::map(m)
                };
                entry(pos.as_str(), value)
            })
            .collect(),
    )
}

fn element_node(e: &Element) -> Node {
    let mut m = vec![entry("type", Node::string(e.type_name()))];
    if !e.class.is_empty() {
        m.push(entry("class", string_list(&e.class)));
    }
    opt_string(&mut m, "name", e.name.as_ref());
    opt_string(&mut m, "description", e.description.as_ref());
    // An icon element writes its own, before the caption.
    if !matches!(e.body, Body::Icon { .. }) {
        if let Some(icon) = e.body.icon() {
            m.push(entry("icon", Node::string(icon.to_string())));
        }
    }
    match &e.body {
        Body::Box {
            shape, text, badge, ..
        } => {
            if *shape != Shape::Rectangle {
                m.push(entry("shape", Node::string(shape.as_str())));
            }
            if let Some(t) = text {
                m.push(entry("text", parts_node(t, Position::Center)));
            }
            if let Some(b) = badge {
                m.push(entry("badge", parts_node(b, Position::TopRight)));
            }
        }
        Body::Text { text } => m.push(entry("text", Node::string(text.clone()))),
        Body::Sequence(s) => sequence::entries(&mut m, s),
        Body::Svg(svg) => {
            use crate::model::svg::{SvgFit, SvgSource};
            let (key, value) = match &svg.source {
                SvgSource::Inline(t) => ("inline", t),
                SvgSource::File(t) => ("file", t),
            };
            m.push(entry(
                "source",
                Node::map(vec![entry(key, Node::string(value.clone()))]),
            ));
            if svg.fit == SvgFit::Stretch {
                m.push(entry("fit", Node::raw("stretch")));
            }
            if !svg.anchors.is_empty() {
                let anchors = svg.anchors.iter().map(|(id, p)| {
                    let point = p.iter().map(|n| Node::raw(n.to_string())).collect();
                    entry(id.as_str(), Node::flow(point))
                });
                m.push(entry("anchors", Node::map(anchors.collect())));
            }
        }
        Body::Icon { icon, text } => {
            m.push(entry("icon", Node::string(icon.clone())));
            if let Some(t) = text {
                m.push(entry("text", Node::string(t.clone())));
            }
        }
        Body::Container(c) => container_head(&mut m, c),
        Body::Table(t) => table_entries(&mut m, t),
        Body::Entity(t) => entity_entries(&mut m, t),
    }
    if let Some(p) = &e.at {
        m.push(entry("at", value_pair(p)));
    }
    if let Some([h, v]) = &e.anchor {
        m.push(entry(
            "anchor",
            Node::flow(vec![Node::string(h.as_str()), Node::string(v.as_str())]),
        ));
    }
    for (key, pair) in [
        ("size", &e.size),
        ("min-size", &e.min_size),
        ("max-size", &e.max_size),
    ] {
        if let Some(p) = pair {
            m.push(entry(key, value_pair(p)));
        }
    }
    if let Some(w) = &e.max_width {
        m.push(entry("max-width", length_node(w)));
    }
    if let Some(margin) = &e.margin {
        m.push(entry("margin", edges_node(margin)));
    }
    if e.order != 0 {
        m.push(entry("order", Node::raw(e.order.to_string())));
    }
    if e.z != 0 {
        m.push(entry("z", Node::raw(e.z.to_string())));
    }
    if !e.meta.is_empty() {
        m.push(entry("meta", scalar_map(&e.meta)));
    }
    if let Some(s) = &e.style {
        m.push(entry("style", style_node(s)));
    }
    if let Body::Container(c) = &e.body {
        container_tail(&mut m, c);
    }
    Node::map(m)
}

fn map_node<T>(m: &IndexMap<Id, T>, f: impl Fn(&T) -> Node) -> Node {
    Node::map(m.iter().map(|(k, v)| entry(k.as_str(), f(v))).collect())
}

fn class_style(m: &mut Vec<Entry>, class: &[String], style: Option<&Style>) {
    if !class.is_empty() {
        m.push(entry("class", string_list(class)));
    }
    if let Some(s) = style {
        m.push(entry("style", style_node(s)));
    }
}

fn column_node(c: &Column) -> Node {
    if c.width.is_none() && c.align.is_none() {
        return Node::string(c.header.clone());
    }
    let mut m = Vec::new();
    if !c.header.is_empty() {
        m.push(entry("header", Node::string(c.header.clone())));
    }
    match &c.width {
        None => {}
        Some(ColumnWidth::Fit) => m.push(entry("width", Node::string("fit"))),
        Some(ColumnWidth::Fill) => m.push(entry("width", Node::string("fill"))),
        Some(ColumnWidth::Fixed(l)) => m.push(entry("width", length_node(l))),
    }
    if let Some(a) = c.align {
        m.push(entry("align", Node::string(a.as_str())));
    }
    Node::map(m)
}

fn cell_node(c: &Cell) -> Node {
    if c.badge.is_none() && c.part.is_plain() {
        return Node::string(c.part.text.clone());
    }
    let mut m = vec![entry("text", Node::string(c.part.text.clone()))];
    opt_string(&mut m, "badge", c.badge.as_ref());
    class_style(&mut m, &c.part.class, c.part.style.as_ref());
    Node::map(m)
}

fn table_entries(m: &mut Vec<Entry>, t: &Table) {
    opt_string(m, "title", t.title.as_ref());
    m.push(entry("columns", map_node(&t.columns, column_node)));
    if !t.rows.is_empty() {
        m.push(entry(
            "rows",
            map_node(&t.rows, |cells| map_node(cells, cell_node)),
        ));
    }
    if !t.row_styles.is_empty() {
        m.push(entry(
            "row-styles",
            map_node(&t.row_styles, |r| {
                let mut m = Vec::new();
                class_style(&mut m, &r.class, r.style.as_ref());
                Node::map(m)
            }),
        ));
    }
}

fn attribute_node(a: &Attribute) -> Node {
    let plain = a.key.is_empty()
        && !a.nullable
        && a.references.is_none()
        && a.class.is_empty()
        && a.style.is_none();
    if plain {
        return Node::string(a.data_type.clone());
    }
    let mut m = vec![entry("type", Node::string(a.data_type.clone()))];
    match a.key.as_slice() {
        [] => {}
        [one] => m.push(entry("key", Node::string(one.as_str()))),
        many => m.push(entry(
            "key",
            Node::flow(many.iter().map(|k| Node::string(k.as_str())).collect()),
        )),
    }
    if a.nullable {
        m.push(entry("nullable", Node::raw("true")));
    }
    opt_string(&mut m, "references", a.references.as_ref());
    class_style(&mut m, &a.class, a.style.as_ref());
    Node::map(m)
}

fn entity_entries(m: &mut Vec<Entry>, e: &Entity) {
    opt_string(m, "title", e.title.as_ref());
    m.push(entry("columns", map_node(&e.columns, attribute_node)));
}

fn container_head(m: &mut Vec<Entry>, c: &Container) {
    if c.kind != ContainerKind::Group {
        m.push(entry("kind", Node::string(c.kind.as_str())));
    }
    if let Some(l) = &c.layout {
        m.push(entry("layout", layout_node(l)));
    }
    if let Some(p) = &c.padding {
        m.push(entry("padding", edges_node(p)));
    }
    if c.clip {
        m.push(entry("clip", Node::raw("true")));
    }
}

fn container_tail(m: &mut Vec<Entry>, c: &Container) {
    if !c.styles.is_empty() {
        m.push(entry(
            "styles",
            Node::seq(c.styles.iter().map(rule_node).collect()),
        ));
    }
    if !c.slots.is_empty() {
        m.push(entry(
            "slots",
            Node::map(
                c.slots
                    .iter()
                    .map(|(name, slot)| {
                        let node = match slot {
                            Slot::Text(t) => Node::string(t.clone()),
                            Slot::Element(e) => element_node(e),
                        };
                        entry(name, node)
                    })
                    .collect(),
            ),
        ));
    }
    if !c.children.is_empty() {
        m.push(entry(
            "children",
            Node::map(
                c.children
                    .iter()
                    .map(|(id, e)| entry(id.as_str(), element_node(e)))
                    .collect(),
            ),
        ));
    }
}

fn layout_node(l: &Layout) -> Node {
    let mut m = vec![entry("mode", Node::string(l.mode.as_str()))];
    if let Some(d) = l.direction {
        m.push(entry("direction", Node::string(d.as_str())));
    }
    if let Some(g) = &l.gap {
        m.push(entry("gap", length_node(g)));
    }
    if let Some(a) = l.align {
        m.push(entry("align", Node::string(a.as_str())));
    }
    if let Some(j) = l.justify {
        m.push(entry("justify", Node::string(j.as_str())));
    }
    if let Some(c) = l.columns {
        m.push(entry("columns", Node::raw(c.to_string())));
    }
    if let Some(w) = l.wrap {
        m.push(entry("wrap", Node::raw(w.to_string())));
    }
    Node::map(m)
}

fn label_node(l: &Label) -> Node {
    let mut m = vec![entry("text", Node::string(l.text.clone()))];
    match l.at {
        LabelPos::Mid => {}
        LabelPos::Start | LabelPos::End => m.push(entry("at", Node::string(l.at.text()))),
        LabelPos::Fraction(_) => m.push(entry("at", Node::quoted(l.at.text()))),
    }
    if let Some(off) = &l.offset {
        m.push(entry(
            "offset",
            Node::flow(off.iter().map(length_node).collect()),
        ));
    }
    if l.align != LabelAlign::Center {
        m.push(entry("align", Node::string(l.align.as_str())));
    }
    Node::map(m)
}

fn callout_node(c: &Callout) -> Node {
    let mut m = vec![entry("text", Node::string(c.text.clone()))];
    if let Some(n) = &c.marker {
        m.push(entry("marker", Node::string(n.clone())));
    }
    if !c.class.is_empty() {
        m.push(entry("class", string_list(&c.class)));
    }
    if let Some(d) = &c.description {
        m.push(entry("description", Node::string(d.clone())));
    }
    if let Some(t) = &c.target {
        m.push(entry("target", target_node(t)));
    }
    if let Some(at) = &c.at {
        m.push(entry("at", value_pair(at)));
    }
    if let Some(s) = &c.style {
        m.push(entry("style", style_node(s)));
    }
    Node::map(m)
}

fn target_node(t: &CalloutTarget) -> Node {
    match t {
        CalloutTarget::Point(p) => value_pair(p),
        CalloutTarget::Ref(r) => Node::string(r.to_string()),
    }
}

fn marker_node(c: &NoteMarker) -> Node {
    let mut m = vec![entry("label", Node::string(c.label.clone()))];
    if !c.class.is_empty() {
        m.push(entry("class", string_list(&c.class)));
    }
    if let Some(d) = &c.description {
        m.push(entry("description", Node::string(d.clone())));
    }
    m.push(entry("target", target_node(&c.target)));
    if let Some(s) = &c.style {
        m.push(entry("style", style_node(s)));
    }
    Node::map(m)
}

fn legend_node(l: &Legend) -> Node {
    let mut m = vec![entry("title", Node::string(l.title.clone()))];
    if !l.class.is_empty() {
        m.push(entry("class", string_list(&l.class)));
    }
    if let Some(at) = &l.at {
        m.push(entry("at", value_pair(at)));
    }
    if let Some(s) = &l.style {
        m.push(entry("style", style_node(s)));
    }
    Node::map(m)
}

fn connector_node(c: &Connector) -> Node {
    let mut m = vec![
        entry("from", Node::string(c.from.to_string())),
        entry("to", Node::string(c.to.to_string())),
    ];
    if let Some(r) = &c.route {
        m.push(entry("route", route_node(r)));
    }
    if let Some(e) = &c.ends {
        let mut ends = Vec::new();
        if let Some(f) = e.from {
            ends.push(entry("from", Node::string(f.as_str())));
        }
        if let Some(t) = e.to {
            ends.push(entry("to", Node::string(t.as_str())));
        }
        m.push(entry("ends", Node::map(ends)));
    }
    if let Some(card) = &c.cardinality {
        let mut pairs = Vec::new();
        if let Some(f) = card.from {
            pairs.push(entry("from", Node::string(f.as_str())));
        }
        if let Some(t) = card.to {
            pairs.push(entry("to", Node::string(t.as_str())));
        }
        if let Some(n) = card.notation {
            pairs.push(entry("notation", Node::string(n.as_str())));
        }
        m.push(entry("cardinality", Node::map(pairs)));
    }
    if let Some(j) = c.jumps {
        m.push(entry("jumps", Node::string(j.as_str())));
    }
    if !c.class.is_empty() {
        m.push(entry("class", string_list(&c.class)));
    }
    opt_string(&mut m, "name", c.name.as_ref());
    opt_string(&mut m, "description", c.description.as_ref());
    if !c.labels.is_empty() {
        m.push(entry(
            "labels",
            Node::seq(c.labels.iter().map(label_node).collect()),
        ));
    }
    if !c.meta.is_empty() {
        m.push(entry("meta", scalar_map(&c.meta)));
    }
    if let Some(s) = &c.style {
        m.push(entry("style", style_node(s)));
    }
    Node::map(m)
}

fn route_node(r: &Route) -> Node {
    let mut m = Vec::new();
    if r.style != RouteStyle::Elbow {
        m.push(entry("style", Node::string(r.style.as_str())));
    }
    if let Some(s) = r.exit {
        m.push(entry("exit", Node::string(s.as_str())));
    }
    if let Some(s) = r.enter {
        m.push(entry("enter", Node::string(s.as_str())));
    }
    if !r.via.is_empty() {
        m.push(entry(
            "via",
            Node::seq(r.via.iter().map(value_pair).collect()),
        ));
    }
    if !r.segments.is_empty() {
        m.push(entry(
            "segments",
            Node::map(
                r.segments
                    .iter()
                    .map(|(i, v)| entry(&i.to_string(), value_node(v)))
                    .collect(),
            ),
        ));
    }
    Node::map(m)
}

fn canvas_node(c: &Canvas) -> Node {
    let mut m = Vec::new();
    match c.size {
        CanvasSize::Auto => {}
        CanvasSize::Fixed(w, h) => m.push(entry(
            "size",
            Node::flow(vec![Node::raw(w.to_string()), Node::raw(h.to_string())]),
        )),
    }
    opt_string(&mut m, "background", c.background.as_ref());
    Node::map(m)
}

/// Builds the canonical node tree for a model.
#[must_use]
pub fn to_node(d: &Diagram) -> Node {
    let mut m = vec![entry("boxscape", Node::string(d.boxscape.clone()))];
    opt_string(&mut m, "title", d.title.as_ref());
    opt_string(&mut m, "description", d.description.as_ref());
    opt_string(&mut m, "source", d.source.as_ref());
    if !d.theme.is_empty() {
        m.push(entry("theme", string_list(&d.theme)));
    }
    if !d.tokens.is_empty() {
        m.push(entry("tokens", scalar_map(&d.tokens)));
    }
    if !d.styles.is_empty() {
        m.push(entry(
            "styles",
            Node::seq(d.styles.iter().map(rule_node).collect()),
        ));
    }
    if let Some(c) = &d.canvas {
        m.push(entry("canvas", canvas_node(c)));
    }
    if !d.elements.is_empty() {
        m.push(entry(
            "elements",
            Node::map(
                d.elements
                    .iter()
                    .map(|(id, e)| entry(id.as_str(), element_node(e)))
                    .collect(),
            ),
        ));
    }
    if !d.connectors.is_empty() {
        m.push(entry(
            "connectors",
            Node::map(
                d.connectors
                    .iter()
                    .map(|(id, c)| entry(id.as_str(), connector_node(c)))
                    .collect(),
            ),
        ));
    }
    if !d.callouts.is_empty() {
        m.push(entry(
            "callouts",
            Node::map(
                d.callouts
                    .iter()
                    .map(|(id, c)| entry(id.as_str(), callout_node(c)))
                    .collect(),
            ),
        ));
    }
    if !d.markers.is_empty() {
        m.push(entry(
            "markers",
            Node::map(
                d.markers
                    .iter()
                    .map(|(id, c)| entry(id.as_str(), marker_node(c)))
                    .collect(),
            ),
        ));
    }
    if let Some(l) = &d.legend {
        m.push(entry("legend", legend_node(l)));
    }
    Node::map(m)
}

/// Comments keyed by property path, so they follow their node through canonicalization.
///
/// Items of the order-normalized lists `class` and `labels` are keyed by content, not position, so a
/// comment stays with its class or label when the list is re-sorted.
#[derive(Debug, Default)]
struct CommentTable {
    map: BTreeMap<String, (Vec<String>, Option<String>)>,
}

fn join(path: &str, seg: &str) -> String {
    if path.is_empty() {
        seg.to_string()
    } else {
        format!("{path}.{seg}")
    }
}

/// The path segment for item `i` of the list at `path` named `list`.
fn item_segment(list: &str, i: usize, item: &Node) -> String {
    match (list, &item.kind) {
        ("class", Kind::Scalar { value, .. }) => value.clone(),
        ("labels", Kind::Map(_)) => match item.get("text").map(|n| &n.kind) {
            Some(Kind::Scalar { value, .. }) => value.clone(),
            _ => i.to_string(),
        },
        _ => i.to_string(),
    }
}

impl CommentTable {
    fn from_root(root: &Node) -> Self {
        let mut t = Self::default();
        t.walk(root, "", "");
        t
    }

    fn walk(&mut self, node: &Node, path: &str, name: &str) {
        match &node.kind {
            Kind::Map(entries) => {
                for e in entries {
                    let p = join(path, &e.key);
                    self.note(&p, &e.value);
                    self.walk(&e.value, &p, &e.key);
                }
            }
            Kind::Seq { items, .. } => {
                for (i, item) in items.iter().enumerate() {
                    let p = join(path, &item_segment(name, i, item));
                    self.note(&p, item);
                    self.walk(item, &p, "");
                }
            }
            _ => {}
        }
    }

    fn note(&mut self, path: &str, node: &Node) {
        if !node.leading.is_empty() || node.trailing.is_some() {
            self.map
                .entry(path.to_string())
                .or_insert_with(|| (node.leading.clone(), node.trailing.clone()));
        }
    }

    fn attach(&self, node: &mut Node, path: &str) {
        self.attach_named(node, path, "");
    }

    fn attach_named(&self, node: &mut Node, path: &str, name: &str) {
        match &mut node.kind {
            Kind::Map(entries) => {
                for e in entries {
                    let p = join(path, &e.key);
                    self.apply(&p, &mut e.value);
                    self.attach_named(&mut e.value, &p, &e.key);
                }
            }
            Kind::Seq { items, .. } => {
                for (i, item) in items.iter_mut().enumerate() {
                    let p = join(path, &item_segment(name, i, item));
                    self.apply(&p, item);
                    self.attach_named(item, &p, "");
                }
            }
            _ => {}
        }
    }

    fn apply(&self, path: &str, node: &mut Node) {
        if let Some((leading, trailing)) = self.map.get(path) {
            node.leading.clone_from(leading);
            node.trailing.clone_from(trailing);
        }
    }
}
