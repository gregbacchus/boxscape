//! Container layout (contracts/layout.md): sizes, positions, slots, overflow and cycles.
//!
//! Quantities (a node's size, position and absolute origin) are evaluated on demand and memoized.
//! Asking for a quantity that is being computed is a cycle (`layout.cycle`). All arithmetic is on
//! integer thousandths; a result outside the range is `resolve.overflow`.

// INVARIANT: node indices are produced only by `Engine::add_node` (positions in `self.nodes`) and
// are never removed, and the index-based vectors below (`items`, `sizes`, `col_w`, `row_h`, `x0`,
// `y0`) are sized from the same enumeration they are indexed by, so indexing cannot go out of
// range. Geometry code also uses short names (`x`, `y`, `w`, `h`) on purpose.
#![allow(
    clippy::indexing_slicing,
    clippy::many_single_char_names,
    clippy::too_many_lines
)]

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::Loaded;
use crate::diag::{Diagnostic, Location, code};
use crate::limits::Budget;
use crate::model::Style;
use crate::model::connector::Side;
use crate::model::container::{Align, ContainerKind, Direction, Justify, LayoutMode, Slot};
use crate::model::diagram::CanvasSize;
use crate::model::element::{Body, Edges, Element, Place, Position, Shape};
use crate::model::id::Id;
use crate::model::svg::SvgFit;
use crate::model::theme::Scalar;
use crate::theme::{
    cascade::{Cascade, subject_of},
    tokens,
};
use crate::value::{Keyword, Length, Num, Value};

mod badge;
mod callout;
pub(super) use callout::Annotations;
pub(crate) use callout::NoteStyles;
mod connect;
mod sequence;
mod table;
pub(crate) use sequence::SequencePaint;
pub(crate) use table::TablePaint;
mod zones;

use super::anchors;
use super::num::{CANVAS_MARGIN_DEFAULT, LINE_HEIGHT_DEFAULT, RANGE_LIMIT};
use super::result::{ElementGeometry, IconGeometry, Point, Rect, SlotGeometry, TextBox};
use super::text::{self, Family, Font, TextLayout};

/// A coordinate axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Axis {
    /// Horizontal.
    X,
    /// Vertical.
    Y,
}

/// The default side of an icon.
const ICON_SIDE: i64 = 48_000;
/// Between a leading icon and its text.
pub(super) const LEAD_GAP: i64 = 6_000;

/// The side of an icon as tall as a line of text.
pub(super) fn line_side(size: i64, line_height: i64) -> i64 {
    rdiv(i128::from(size) * i128::from(line_height), 1000)
}

impl Axis {
    const fn i(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
        }
    }
    const fn other(self) -> Self {
        match self {
            Self::X => Self::Y,
            Self::Y => Self::X,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Q {
    Size(Axis),
    Pos(Axis),
    LPos(Axis),
    Pan(Axis),
    Abs(Axis),
    Nat(Axis),
    Base(Axis),
    Plan,
    Text,
}

/// How an element is sized on one axis.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule {
    Fixed(i64),
    Fit { unset: bool },
    Fill,
    Percent(i64),
    Rel(Value),
}

/// A child's size before fill distribution.
#[derive(Debug, Clone, Copy)]
enum Base {
    Val(i64),
    Fill { min: i64, max: Option<i64> },
}

#[derive(Clone)]
struct TextSpec {
    text: String,
    font: Font,
    substituted: bool,
    size: i64,
    line_height: i64,
    align: text::Align,
    valign: VAlign,
    /// Characters a line may also break after (a table column's `wrap.chars`).
    breaks: String,
}

#[derive(Clone, Copy)]
enum VAlign {
    Top,
    Middle,
    Bottom,
}

struct SlotSpec {
    name: String,
    node: Option<usize>,
    placement: String,
    /// Thickness reserved on its edge; `None` when the slot reserves nothing.
    thickness: Option<i64>,
    pad: [i64; 4],
    align: Option<Align>,
    /// `direction: column`: the text reads vertically, bottom to top (contracts/swim-lanes.md S1).
    turned: bool,
}

/// One node of the layout tree: the root, an element, or slot content.
struct Node<'a> {
    id: Option<&'a Id>,
    el: Cow<'a, Element>,
    path: String,
    parent: Option<usize>,
    style: Rc<Style>,
    zone_styles: Vec<(Position, Style)>,
    slot: Option<String>,
    flow: Vec<usize>,
    explicit: Vec<usize>,
    slots: Vec<SlotSpec>,
    text: Option<TextSpec>,
    /// The texts of a box's `text` map other than `center` (the center is `text`), in reading order.
    zones: Vec<(Position, TextSpec)>,
    /// True when the `text` map is published as `texts` (anything but a plain center).
    texts_published: bool,
    /// The resolved style of each badge of a box, by position.
    badge_styles: Vec<(Position, crate::model::theme::Style)>,
    pad: [i64; 4],
    margin: [i64; 4],
    kind: Option<ContainerKind>,
    /// The icon drawn before the text of a box or a container title.
    lead: Option<String>,
    table: Option<Rc<table::TableSpec>>,
    sequence: Option<Rc<sequence::Laid>>,
}

/// The arrangement of a container's in-flow children, relative to its content box.
#[derive(Debug, Clone, Default)]
struct Plan {
    /// `(child, [x, y, w, h])`.
    rects: Vec<(usize, [i64; 4])>,
    /// Extent of the arranged children (including margins), per axis.
    extent: [i64; 2],
}

impl Plan {
    fn child(&self, n: usize) -> Option<&[i64; 4]> {
        let i = self.rects.binary_search_by_key(&n, |(c, _)| *c).ok()?;
        Some(&self.rects[i].1)
    }
}

/// A child in a stack or flow line.
struct Item {
    c: usize,
    main: Base,
    cross: Base,
    mm: (i64, i64),
    cm: (i64, i64),
    cross_unset: bool,
}

/// Private paint data retained only until rasterization.
#[derive(Default)]
pub(crate) struct PaintStyles {
    pub elements: BTreeMap<Id, Rc<Style>>,
    pub connectors: BTreeMap<Id, Rc<Style>>,
    pub slots: BTreeMap<Id, BTreeMap<String, Rc<Style>>>,
    pub badges: BTreeMap<Id, Vec<(Position, Style)>>,
    pub zones: BTreeMap<Id, Vec<(Position, Style)>>,
    pub tables: BTreeMap<Id, TablePaint>,
    pub sequences: BTreeMap<Id, SequencePaint>,
    pub notes: NoteStyles,
}

/// The layout engine.
pub struct Engine<'a> {
    loaded: &'a Loaded,
    nodes: Vec<Node<'a>>,
    tables: HashMap<usize, Rc<crate::geom::result::TableGeometry>>,
    shared_tables: BTreeMap<String, Rc<table::Shared>>,
    note_styles: callout::NoteStyles,
    node_ids: BTreeMap<&'a Id, usize>,
    labeled_pairs: BTreeMap<(usize, usize), Vec<&'a Id>>,
    cascade: Cascade,
    connector_styles: BTreeMap<Id, Rc<Style>>,
    canvas: Option<(i64, i64)>,
    vals: HashMap<(usize, Q), i64>,
    plans: HashMap<usize, Rc<Plan>>,
    texts: HashMap<usize, Option<Rc<TextLayout>>>,
    active: HashSet<(usize, Q)>,
    stack: Vec<(usize, Q)>,
    cycles: BTreeSet<Vec<usize>>,
    overflowed: BTreeSet<(usize, &'static str)>,
    substituted: BTreeSet<String>,
    /// Diagnostics found so far.
    pub diags: Vec<Diagnostic>,
    budget: Budget,
    aborted: bool,
    conn_bounds: Option<[i64; 4]>,
    /// The badges of each node, filled by `finish`.
    badges: BTreeMap<usize, Vec<badge::BadgeRect>>,
    zone_cache: HashMap<usize, Rc<Vec<zones::ZoneLayout>>>,
}

fn rdiv(a: i128, d: i128) -> i64 {
    if d == 0 {
        return 0;
    }
    let q = (2 * a.abs() + d.abs()) / (2 * d.abs());
    let q = if (a < 0) == (d < 0) { q } else { -q };
    i64::try_from(q).unwrap_or(if q < 0 { i64::MIN } else { i64::MAX })
}

fn pct(len: i64, p: i64) -> i64 {
    rdiv(i128::from(len) * i128::from(p), 100_000)
}

fn num_of(style: &crate::model::theme::Style, key: &str) -> Option<i64> {
    match style.0.get(key) {
        Some(Scalar::Number(n)) => Some(n.thousandths()),
        _ => None,
    }
}

fn text_of<'s>(style: &'s crate::model::theme::Style, key: &str) -> Option<&'s str> {
    match style.0.get(key) {
        Some(Scalar::Text(t)) => Some(t.as_str()),
        _ => None,
    }
}

impl<'a> Engine<'a> {
    /// Builds the layout tree for the loaded diagram. `None` when there is no diagram.
    #[must_use]
    pub fn new(loaded: &'a Loaded, budget: Budget) -> Option<Self> {
        Self::with_cascade(loaded, budget, Cascade::default())
    }
    pub(super) fn with_cascade(
        loaded: &'a Loaded,
        budget: Budget,
        cascade: Cascade,
    ) -> Option<Self> {
        let diagram = loaded.diagram.as_ref()?;
        let canvas = match diagram.canvas.as_ref().map(|c| c.size) {
            Some(CanvasSize::Fixed(w, h)) => Some((w.thousandths(), h.thousandths())),
            _ => None,
        };
        let mut e = Self {
            loaded,
            nodes: Vec::new(),
            tables: HashMap::new(),
            shared_tables: BTreeMap::new(),
            note_styles: callout::NoteStyles::default(),
            node_ids: BTreeMap::new(),
            labeled_pairs: BTreeMap::new(),
            cascade,
            connector_styles: BTreeMap::new(),
            canvas,
            vals: HashMap::new(),
            plans: HashMap::new(),
            texts: HashMap::new(),
            active: HashSet::new(),
            stack: Vec::new(),
            cycles: BTreeSet::new(),
            overflowed: BTreeSet::new(),
            substituted: BTreeSet::new(),
            diags: Vec::new(),
            budget,
            aborted: false,
            conn_bounds: None,
            badges: BTreeMap::new(),
            zone_cache: HashMap::new(),
        };
        let root = Element::new(Body::Container(
            crate::model::container::Container::default(),
        ));
        for id in diagram.connectors.keys() {
            if let Some(style) = e.cascade.connector(loaded, id) {
                e.connector_styles.insert(id.clone(), Rc::new(style));
            }
        }
        // The root lays out like an unstyled container: it takes the theme's container `gap` (never its
        // padding, fill or stroke) so unplaced elements are spaced like a container's children.
        let root_style = e.cascade.element(loaded, &[&root]);
        e.nodes.push(Node {
            id: None,
            el: Cow::Owned(root),
            path: String::new(),
            parent: None,
            style: Rc::new(root_style),
            zone_styles: Vec::new(),
            slot: None,
            flow: Vec::new(),
            explicit: Vec::new(),
            slots: Vec::new(),
            text: None,
            zones: Vec::new(),
            texts_published: false,
            badge_styles: Vec::new(),
            pad: [0; 4],
            margin: [0; 4],
            kind: None,
            table: None,
            sequence: None,
            lead: None,
        });
        let mut flow = Vec::new();
        let mut explicit = Vec::new();
        for (id, el) in &diagram.elements {
            let mut chain: Vec<&Element> = Vec::new();
            let idx = e.build(el, Some(id), format!("elements.{id}"), 0, &mut chain);
            if el.at.is_some() {
                explicit.push(idx);
            } else {
                flow.push(idx);
            }
        }
        e.sort_flow(&mut flow);
        if let Some(root) = e.nodes.first_mut() {
            root.flow = flow;
            root.explicit = explicit;
        }
        for (i, node) in e.nodes.iter().enumerate() {
            if let Some(id) = node.id {
                e.node_ids.entry(id).or_insert(i);
            }
        }
        e.share_columns();
        for (id, c) in &diagram.connectors {
            if !c.labels.is_empty() || c.cardinality.is_some() {
                if let (Some(&a), Some(&b)) = (e.node_ids.get(&c.from.id), e.node_ids.get(&c.to.id))
                {
                    e.labeled_pairs
                        .entry((a.min(b), a.max(b)))
                        .or_default()
                        .push(id);
                }
            }
        }
        Some(e)
    }

    pub(super) fn into_styles(self) -> PaintStyles {
        let mut out = PaintStyles {
            notes: self.note_styles,
            connectors: self.connector_styles,
            ..Default::default()
        };
        for node in &self.nodes {
            if let Some(id) = node.id {
                for slot in &node.slots {
                    if let Some(n) = slot.node {
                        out.slots
                            .entry(id.clone())
                            .or_default()
                            .insert(slot.name.clone(), Rc::clone(&self.nodes[n].style));
                    }
                }
            }
        }
        for node in self.nodes {
            if let Some(id) = node.id {
                if let Some(t) = &node.table {
                    out.tables.insert(id.clone(), t.paint.clone());
                }
                if let Some(s) = &node.sequence {
                    out.sequences.insert(id.clone(), s.paint.clone());
                }
                out.elements.insert(id.clone(), node.style);
                if !node.badge_styles.is_empty() {
                    out.badges.insert(id.clone(), node.badge_styles);
                }
                if !node.zone_styles.is_empty() {
                    out.zones.insert(id.clone(), node.zone_styles);
                }
            }
        }
        out
    }

    /// True when the work budget ran out (a `limit.work` diagnostic was recorded).
    #[must_use]
    pub const fn aborted(&self) -> bool {
        self.aborted
    }

    fn spend(&mut self, n: u64) -> bool {
        if self.aborted {
            return true;
        }
        if let Some(d) = self.budget.spend(n) {
            self.diags.push(d);
            self.aborted = true;
        }
        self.aborted
    }

    fn sort_flow(&self, v: &mut [usize]) {
        v.sort_by(|a, b| {
            // Nodes are numbered in authored order, so the index breaks ties in document order.
            let (na, nb) = (&self.nodes[*a], &self.nodes[*b]);
            (na.el.order, *a).cmp(&(nb.el.order, *b))
        });
    }

    fn token(&self, name: &str) -> i64 {
        match self.loaded.themes.tokens.get(name) {
            Some(Scalar::Number(n)) => n.thousandths(),
            _ => 0,
        }
    }

    fn length(&self, l: &Length) -> i64 {
        match l {
            Length::Fixed(n) => n.thousandths(),
            Length::Token(t) => self.token(t),
        }
    }

    fn edges(&self, e: &Edges) -> [i64; 4] {
        match e {
            Edges::All(l) => [self.length(l); 4],
            Edges::Each([t, r, b, l]) => [
                self.length(t),
                self.length(r),
                self.length(b),
                self.length(l),
            ],
        }
    }

    fn style_edges(style: &crate::model::theme::Style, key: &str) -> [i64; 4] {
        match style.0.get(key) {
            Some(Scalar::Number(n)) => [n.thousandths(); 4],
            Some(Scalar::List(l)) if l.len() == 4 => {
                let g = |i: usize| match l.get(i) {
                    Some(Scalar::Number(n)) => n.thousandths(),
                    _ => 0,
                };
                [g(0), g(1), g(2), g(3)]
            }
            _ => [0; 4],
        }
    }

    /// The cap half-size of cylinder `n` at its resolved size.
    fn cylinder_cap_of(&mut self, n: usize) -> i64 {
        let (w, h) = (self.size(n, Axis::X), self.size(n, Axis::Y));
        anchors::cylinder_cap(w, h)
    }

    /// The axis a cylinder's caps lie along (`y` upright, `x` lying), or `None` for any other shape.
    fn cap_axis(&self, n: usize) -> Option<Axis> {
        match self.shape_of(n).0 {
            Shape::Cylinder => Some(Axis::Y),
            Shape::CylinderHorizontal => Some(Axis::X),
            _ => None,
        }
    }

    /// The outline shape and corner radius of node `n` (rectangle for anything but a box).
    fn shape_of(&self, n: usize) -> (Shape, i64) {
        let shape = match &self.nodes[n].el.body {
            Body::Box { shape, .. } => *shape,
            _ => Shape::Rectangle,
        };
        let radius = match self.nodes[n].style.0.get("radius") {
            Some(Scalar::Number(v)) => v.thousandths(),
            _ => 0,
        };
        (shape, radius)
    }

    /// The anchors the art of node `n` declares, at the rectangle `r`.
    fn art_anchors(&self, n: usize, r: [i64; 4]) -> Vec<(String, [i64; 2])> {
        let Some(Body::Svg(svg)) = self.nodes.get(n).map(|node| &node.el.body) else {
            return Vec::new();
        };
        if svg.anchors.is_empty() {
            return Vec::new();
        }
        let Some(art) = self
            .loaded
            .art(&svg.source)
            .and_then(|t| crate::svg::inspect(t).ok())
        else {
            return Vec::new();
        };
        let placed = crate::svg::place(art.view, r, svg.fit == SvgFit::Stretch);
        svg.anchors
            .iter()
            .map(|(id, p)| (id.to_string(), placed.point(p.map(Num::thousandths))))
            .collect()
    }

    /// The anchors node `n` publishes, in diagram space.
    fn published_anchors(&self, n: usize, r: [i64; 4]) -> BTreeMap<String, Point> {
        let (shape, radius) = self.shape_of(n);
        anchors::anchor_names(shape)
            .iter()
            .filter_map(|name| {
                Some((
                    (*name).to_string(),
                    anchors::anchor(shape, r, radius, name)?,
                ))
            })
            .chain(self.art_anchors(n, r))
            .map(|(name, p)| {
                (
                    name,
                    Point {
                        x: Num::from_thousandths(p[0]),
                        y: Num::from_thousandths(p[1]),
                    },
                )
            })
            .collect()
    }

    // ---- building ----

    fn build<'c>(
        &mut self,
        el: &'a Element,
        id: Option<&'a Id>,
        path: String,
        parent: usize,
        chain: &mut Vec<&'c Element>,
    ) -> usize
    where
        'a: 'c,
    {
        self.add_node(Cow::Borrowed(el), id, path, parent, chain)
    }

    #[allow(clippy::needless_pass_by_value)]
    fn add_node<'c>(
        &mut self,
        el: Cow<'a, Element>,
        id: Option<&'a Id>,
        path: String,
        parent: usize,
        chain: &mut Vec<&'c Element>,
    ) -> usize
    where
        'a: 'c,
    {
        let _ = self.spend(1);
        // Adjacent siblings with equal selector inputs share inherited and inline values.
        let style = self
            .nodes
            .last()
            .filter(|prev| {
                prev.parent == Some(parent)
                    && prev.el.style == el.style
                    && subject_of(&prev.el, chain.len()) == subject_of(&el, chain.len())
            })
            .map_or_else(
                || {
                    let mut c: Vec<&Element> = chain.clone();
                    c.push(el.as_ref());
                    Rc::new(self.cascade.element(self.loaded, &c))
                },
                |prev| Rc::clone(&prev.style),
            );
        let idx = self.nodes.len();
        let margin = el.margin.as_ref().map_or([0; 4], |m| self.edges(m));
        let mut node = Node {
            id,
            el: el.clone(),
            path: path.clone(),
            parent: Some(parent),
            style,
            zone_styles: Vec::new(),
            slot: None,
            flow: Vec::new(),
            explicit: Vec::new(),
            slots: Vec::new(),
            text: None,
            zones: Vec::new(),
            texts_published: false,
            badge_styles: Vec::new(),
            pad: [0; 4],
            margin,
            kind: None,
            table: None,
            sequence: None,
            lead: None,
        };
        if !matches!(el.body, Body::Icon { .. }) {
            node.lead = el.body.icon().map(str::to_string);
        }
        match &el.body {
            Body::Container(c) => {
                node.kind = Some(c.kind);
                node.pad = match &c.padding {
                    Some(p) => self.edges(p),
                    None => Self::style_edges(&node.style, "padding"),
                };
            }
            Body::Box { text, badge, .. } => {
                node.pad = Self::style_edges(&node.style, "padding");
                if let Some(map) = badge {
                    let mut c: Vec<&Element> = chain.clone();
                    c.push(el.as_ref());
                    node.badge_styles = map
                        .0
                        .iter()
                        .map(|(pos, part)| {
                            let style = self.cascade.part(
                                self.loaded,
                                &c,
                                "badge",
                                &part.class,
                                part.style.as_ref(),
                            );
                            (*pos, style)
                        })
                        .collect();
                }
                if let Some(map) = text {
                    node.texts_published = map.only_plain(Position::Center).is_none();
                    for (pos, part) in &map.0 {
                        // A plain center keeps the box's own text style, so a string `text` resolves
                        // as before; every other part is styled as a zone (feature 006).
                        let style = if part.is_plain() && *pos == Position::Center {
                            node.style.as_ref()
                        } else {
                            let mut c: Vec<&Element> = chain.clone();
                            c.push(el.as_ref());
                            let zone = self.cascade.part(
                                self.loaded,
                                &c,
                                "zone",
                                &part.class,
                                part.style.as_ref(),
                            );
                            node.zone_styles.push((*pos, zone));
                            &node.zone_styles[node.zone_styles.len() - 1].1
                        };
                        let spec = self.text_spec(style, &part.text, true, &path);
                        if *pos == Position::Center {
                            node.text = Some(spec);
                        } else {
                            node.zones.push((*pos, spec));
                        }
                    }
                }
            }
            Body::Sequence(seq) => {
                node.pad = Self::style_edges(&node.style, "padding");
                node.sequence = Some(Rc::new(self.sequence_layout(
                    el.as_ref(),
                    seq,
                    chain,
                    &path,
                )));
            }
            Body::Table(_) | Body::Entity(_) => {
                let name = id.map_or("", Id::as_str);
                node.table = self
                    .table_spec(el.as_ref(), name, chain, &path)
                    .map(Rc::new);
            }
            Body::Text { text } => {
                node.pad = Self::style_edges(&node.style, "padding");
                node.text = Some(self.text_spec(&node.style, text, false, &path));
            }
            Body::Svg(_) => {
                node.pad = Self::style_edges(&node.style, "padding");
            }
            Body::Icon { text, .. } => {
                node.pad = Self::style_edges(&node.style, "padding");
                node.text = text
                    .as_ref()
                    .map(|t| self.text_spec(&node.style, t, false, &path));
            }
        }
        self.nodes.push(node);
        let real: Option<&'a Element> = match &el {
            Cow::Borrowed(r) => Some(*r),
            Cow::Owned(_) => None,
        };
        if let Some(real) = real {
            let Body::Container(c) = &real.body else {
                return idx;
            };
            let mut flow = Vec::new();
            let mut explicit = Vec::new();
            // Chain for the children: this element is an ancestor.
            {
                chain.push(real);
                for (cid, child) in &c.children {
                    let cidx = self.build(
                        child,
                        Some(cid),
                        format!("{path}.children.{cid}"),
                        idx,
                        chain,
                    );
                    if child.at.is_some() {
                        explicit.push(cidx);
                    } else {
                        flow.push(cidx);
                    }
                }
                let mut specs = Vec::new();
                for name in c.kind.slots() {
                    let node_idx = match c.slots.get(*name) {
                        Some(Slot::Element(se)) => {
                            let n =
                                self.build(se, None, format!("{path}.slots.{name}"), idx, chain);
                            Some(n)
                        }
                        Some(Slot::Text(t)) => {
                            let syn = Element::new(Body::Text { text: t.clone() });
                            let n =
                                self.add_synthetic(syn, format!("{path}.slots.{name}"), idx, chain);
                            Some(n)
                        }
                        None => None,
                    };
                    if let Some(n) = node_idx {
                        if let Some(nn) = self.nodes.get_mut(n) {
                            if *name == "title" {
                                nn.lead.clone_from(&c.icon);
                            }
                            nn.slot = Some((*name).to_string());
                        }
                    }
                    specs.push(self.slot_spec(c.kind, name, node_idx));
                }
                chain.pop();
                self.sort_flow(&mut flow);
                if let Some(me) = self.nodes.get_mut(idx) {
                    me.flow = flow;
                    me.explicit = explicit;
                    me.slots = specs;
                }
            }
        }
        idx
    }

    /// A node for slot text that has no element in the document.
    fn add_synthetic<'c>(
        &mut self,
        syn: Element,
        path: String,
        parent: usize,
        chain: &mut Vec<&'c Element>,
    ) -> usize
    where
        'a: 'c,
    {
        self.add_node(Cow::Owned(syn), None, path, parent, chain)
    }

    fn text_spec(
        &mut self,
        style: &crate::model::theme::Style,
        text: &str,
        is_box: bool,
        path: &str,
    ) -> TextSpec {
        let requested = text_of(style, "font.family").unwrap_or("sans").to_string();
        let weight = match style.0.get("font.weight") {
            Some(Scalar::Number(n)) => u32::try_from(n.thousandths() / 1000).unwrap_or(400),
            Some(Scalar::Text(t)) if t == "bold" => 700,
            _ => 400,
        };
        let sel = text::select_font(&requested, weight);
        if sel.substituted && self.substituted.insert(requested.clone()) {
            self.diags.push(
                Diagnostic::warning(
                    code::TEXT_FONT_SUBSTITUTED,
                    format!(
                        "Font family '{requested}' is not a reference family; '{}' is used for measurement.",
                        sel.font.family.name()
                    ),
                )
                .with_hint("Use 'sans' or 'mono', or accept the mapping.")
                .at(self.loc(path, "style.font.family")),
            );
        }
        let align = match text_of(style, "text.align") {
            Some("start") => text::Align::Start,
            Some("end") => text::Align::End,
            Some("center") => text::Align::Center,
            _ => {
                if is_box {
                    text::Align::Center
                } else {
                    text::Align::Start
                }
            }
        };
        let valign = match text_of(style, "text.valign") {
            Some("top") => VAlign::Top,
            Some("bottom") => VAlign::Bottom,
            Some("middle") => VAlign::Middle,
            _ => {
                if is_box {
                    VAlign::Middle
                } else {
                    VAlign::Top
                }
            }
        };
        TextSpec {
            text: text.to_string(),
            font: sel.font,
            substituted: sel.substituted,
            size: num_of(style, "font.size").unwrap_or(14_000),
            line_height: num_of(style, "line.height").unwrap_or(LINE_HEIGHT_DEFAULT),
            align,
            valign,
            breaks: String::new(),
        }
    }

    fn slot_spec(&self, kind: ContainerKind, name: &str, node: Option<usize>) -> SlotSpec {
        let mut merged: BTreeMap<String, Scalar> = BTreeMap::new();
        for t in &self.loaded.themes.themes {
            if let Some(layout) = t
                .doc
                .containers
                .get(kind.as_str())
                .and_then(|m| m.get(name))
            {
                for (k, v) in &layout.0 {
                    merged.insert(k.clone(), tokens::substitute(&self.loaded.themes.tokens, v));
                }
            }
        }
        let style = crate::model::theme::Style(merged);
        let placement = text_of(&style, "placement").unwrap_or("top").to_string();
        let pad = Self::style_edges(&style, "padding");
        let size = num_of(&style, "size");
        let align = match text_of(&style, "align") {
            Some("start") => Some(Align::Start),
            Some("center") => Some(Align::Center),
            Some("end") => Some(Align::End),
            Some("stretch") => Some(Align::Stretch),
            _ => None,
        };
        let horizontal_edge = matches!(placement.as_str(), "left" | "right");
        let border = placement == "border";
        let thickness = if border {
            None
        } else if let Some(s) = size {
            Some(s)
        } else {
            // Natural thickness needs the slot content; filled in by `slot_thickness` lazily.
            node.map(|_| i64::MIN)
        };
        let _ = horizontal_edge;
        let turned = text_of(&style, "direction") == Some("column");
        SlotSpec {
            name: name.to_string(),
            node,
            placement,
            thickness,
            pad,
            align,
            turned,
        }
    }

    fn loc(&self, path: &str, suffix: &str) -> Location {
        let spans = &self.loaded.spans;
        let full = format!("{path}.{suffix}");
        if spans.get(&full).is_some() {
            spans.location(&full, false)
        } else {
            spans.location(path, true)
        }
    }

    /// `n` for a message: `'id'`, or the unquoted words "the diagram" for the root.
    fn quoted(&self, n: usize) -> String {
        if n == 0 {
            "the diagram".to_string()
        } else {
            format!("'{}'", self.name(n))
        }
    }

    fn name(&self, n: usize) -> String {
        self.nodes
            .get(n)
            .map(|nd| nd.id.map_or_else(|| nd.path.clone(), ToString::to_string))
            .unwrap_or_default()
    }

    // ---- guards, cycles, overflow ----

    fn guard<T>(&mut self, key: (usize, Q), on_cycle: T, f: impl FnOnce(&mut Self) -> T) -> T {
        if self.active.contains(&key) {
            self.report_cycle(key);
            return on_cycle;
        }
        self.active.insert(key);
        self.stack.push(key);
        let r = f(self);
        self.stack.pop();
        self.active.remove(&key);
        r
    }

    fn report_cycle(&mut self, key: (usize, Q)) {
        let start = self.stack.iter().position(|k| *k == key).unwrap_or(0);
        let mut nodes: Vec<usize> = Vec::new();
        for (n, _) in self.stack.iter().skip(start) {
            if !nodes.contains(n) {
                nodes.push(*n);
            }
        }
        self.push_cycle(&nodes);
    }

    fn push_cycle(&mut self, nodes: &[usize]) {
        let mut key = nodes.to_vec();
        key.sort_unstable();
        if !self.cycles.insert(key) {
            return;
        }
        let names: Vec<String> = nodes.iter().map(|n| self.quoted(*n)).collect();
        let mut d = Diagnostic::coded(
            code::LAYOUT_CYCLE,
            format!(
                "The size or position of {} depends on itself.",
                names.join(", ")
            ),
        )
        .with_hint("Give one of these elements a fixed size, or replace the percentage or relative reference with a fixed value. A percentage, 'fill' or relative size or position needs a container (or the diagram, via `canvas.size`) whose size does not depend on its content, and a child cannot be placed relative to the container itself or to an element outside a container that fits its content: give that container a fixed size on that axis, use fixed coordinates, or reference a sibling.");
        for (i, n) in nodes.iter().enumerate() {
            let path = self
                .nodes
                .get(*n)
                .map(|x| x.path.clone())
                .unwrap_or_default();
            let l = self.loaded.spans.location(&path, true);
            d = if i == 0 { d.at(l) } else { d.related(l) };
        }
        self.diags.push(d);
    }

    fn chk(&mut self, n: usize, what: &'static str, v: i64) -> i64 {
        let limit = RANGE_LIMIT;
        if v.abs() <= limit {
            return v;
        }
        if self.overflowed.insert((n, what)) {
            let path = self
                .nodes
                .get(n)
                .map(|x| x.path.clone())
                .unwrap_or_default();
            self.diags.push(
                Diagnostic::error(
                    code::RESOLVE_OVERFLOW,
                    format!(
                        "The {what} of '{}' is outside +/-1000000 diagram units.",
                        self.name(n)
                    ),
                )
                .with_hint("Use smaller coordinates, sizes or percentages.")
                .at(self.loaded.spans.location(&path, true)),
            );
        }
        v.clamp(-limit, limit)
    }

    // ---- rules ----

    fn rule(&self, n: usize, axis: Axis) -> Rule {
        let Some(node) = self.nodes.get(n) else {
            return Rule::Fit { unset: true };
        };
        let Some(pair) = node.el.size.as_ref() else {
            return self.default_rule(n, axis);
        };
        match &pair[axis.i()] {
            Value::Fixed(v) => Rule::Fixed(v.thousandths()),
            Value::Percent(p) => Rule::Percent(p.thousandths()),
            Value::Token(t) => match tokens::resolve(&self.loaded.themes.tokens, t) {
                Some(Scalar::Text(w)) if w == "fit" => Rule::Fit { unset: false },
                _ => Rule::Fixed(self.token(t)),
            },
            Value::Keyword(Keyword::Fit) => Rule::Fit { unset: false },
            Value::Keyword(Keyword::Auto) => Rule::Fit { unset: true },
            Value::Keyword(Keyword::Fill) => Rule::Fill,
            other @ (Value::Relative { .. } | Value::EndRelative { .. }) => {
                Rule::Rel(other.clone())
            }
        }
    }

    /// The rule of an element that has no `size`: boxes take the theme's default box size (the tokens
    /// `size.box.width` and `size.box.height`: a length or `fit`); everything else fits (feature 005, D1).
    fn default_rule(&self, n: usize, axis: Axis) -> Rule {
        let is_box = self
            .nodes
            .get(n)
            .is_some_and(|node| matches!(node.el.body, Body::Box { .. }));
        if !is_box {
            return Rule::Fit { unset: true };
        }
        let name = if axis == Axis::X {
            "size.box.width"
        } else {
            "size.box.height"
        };
        match tokens::resolve(&self.loaded.themes.tokens, name) {
            Some(Scalar::Number(v)) => Rule::Fixed(v.thousandths()),
            _ => Rule::Fit { unset: true },
        }
    }

    /// True when the author left the size of `n` on `axis` unset (absent, or `auto`): alignment `stretch`
    /// may then resize it, even when a theme default gives it a fixed size.
    fn size_unset(&self, n: usize, axis: Axis) -> bool {
        self.nodes.get(n).is_some_and(|node| node.el.size.is_none())
            || matches!(self.rule(n, axis), Rule::Fit { unset: true })
    }

    fn is_explicit(&self, n: usize) -> bool {
        self.nodes.get(n).is_some_and(|x| x.el.at.is_some())
    }

    fn parent_of(&self, n: usize) -> usize {
        self.nodes.get(n).and_then(|x| x.parent).unwrap_or(0)
    }

    fn is_slot(&self, n: usize) -> bool {
        self.nodes.get(n).is_some_and(|x| x.slot.is_some())
    }

    fn layout_of_node(
        &self,
        p: usize,
    ) -> (LayoutMode, Direction, i64, Align, Justify, usize, bool) {
        let Some(node) = self.nodes.get(p) else {
            return (
                LayoutMode::Flow,
                Direction::Row,
                0,
                Align::Start,
                Justify::Start,
                1,
                false,
            );
        };
        let Body::Container(c) = &node.el.body else {
            return (
                LayoutMode::Flow,
                Direction::Row,
                0,
                Align::Start,
                Justify::Start,
                1,
                false,
            );
        };
        let l = c.layout.as_ref();
        let mode = l.map_or(LayoutMode::Flow, |l| l.mode);
        let gap = match l.and_then(|l| l.gap.as_ref()) {
            Some(g) => self.length(g),
            None => num_of(&node.style, "gap").unwrap_or(0),
        };
        let wrap = l.and_then(|l| l.wrap).unwrap_or(false);
        let mode = if mode == LayoutMode::Stack && wrap {
            LayoutMode::Flow
        } else {
            mode
        };
        (
            mode,
            l.and_then(|l| l.direction).unwrap_or(Direction::Row),
            gap.max(0),
            l.and_then(|l| l.align).unwrap_or(Align::Start),
            l.and_then(|l| l.justify).unwrap_or(Justify::Start),
            usize::try_from(l.and_then(|l| l.columns).unwrap_or(1).max(1)).unwrap_or(1),
            c.clip,
        )
    }

    // ---- slots ----

    /// The natural thickness of slot `i` of container `p` (when it reserves space).
    fn slot_thickness(&mut self, p: usize, i: usize) -> Option<i64> {
        let spec = self.nodes.get(p)?.slots.get(i)?;
        let t = spec.thickness?;
        if t != i64::MIN {
            return Some(t);
        }
        let (node, placement, pad) = (spec.node?, spec.placement.clone(), spec.pad);
        let horizontal = matches!(placement.as_str(), "left" | "right");
        let (axis, p0, p1) = if horizontal {
            (Axis::X, pad[3], pad[1])
        } else {
            (Axis::Y, pad[0], pad[2])
        };
        let nat = self.slot_natural(node, axis);
        Some(nat + p0 + p1)
    }

    /// A slot node's own size on `axis`: fixed or natural.
    fn slot_natural(&mut self, node: usize, axis: Axis) -> i64 {
        match self.rule(node, axis) {
            Rule::Fixed(v) => v,
            _ => self.natural(node, axis),
        }
    }

    /// Thickness reserved on each edge by slots, `[top, right, bottom, left]`.
    fn reserve(&mut self, p: usize) -> [i64; 4] {
        let count = self.nodes.get(p).map_or(0, |n| n.slots.len());
        let mut r = [0i64; 4];
        for i in 0..count {
            let Some(t) = self.slot_thickness(p, i) else {
                continue;
            };
            let placement = self.nodes[p].slots[i].placement.clone();
            let side = match placement.as_str() {
                "top" | "top-left" | "top-right" => 0,
                "right" => 1,
                "bottom" | "bottom-left" | "bottom-right" => 2,
                "left" => 3,
                _ => continue,
            };
            r[side] += t;
        }
        r
    }

    /// Where the content box starts on each edge, `[top, right, bottom, left]`: the container's
    /// padding, or on an edge with slot bands the larger of the padding and the thickness the bands
    /// reserve there (the bands sit at the edge, not inside the padding; contracts/swim-lanes.md S5).
    fn content_edges(&mut self, p: usize) -> [i64; 4] {
        let pad = self.nodes.get(p).map_or([0; 4], |n| n.pad);
        let r = self.reserve(p);
        let edge = |i: usize| {
            let (pad, band) = (
                pad.get(i).copied().unwrap_or(0),
                r.get(i).copied().unwrap_or(0),
            );
            if band > 0 { pad.max(band) } else { pad }
        };
        [edge(0), edge(1), edge(2), edge(3)]
    }

    fn content_offset(&mut self, p: usize, axis: Axis) -> i64 {
        let e = self.content_edges(p);
        match axis {
            Axis::X => e[3],
            Axis::Y => e[0],
        }
    }

    fn content_inset(&mut self, p: usize, axis: Axis) -> i64 {
        let e = self.content_edges(p);
        match axis {
            Axis::X => e[1] + e[3],
            Axis::Y => e[0] + e[2],
        }
    }

    /// The size of `p`'s content box on `axis`, asked on behalf of `asker`.
    fn content_size(&mut self, p: usize, axis: Axis, asker: usize) -> i64 {
        if p == 0 {
            if let Some((w, h)) = self.canvas {
                return if axis == Axis::X { w } else { h };
            }
            self.push_cycle(&[asker]);
            return 0;
        }
        let s = self.size(p, axis);
        (s - self.content_inset(p, axis)).max(0)
    }

    // ---- quantities ----

    /// The size of `n` on `axis` (its border box).
    pub fn size(&mut self, n: usize, axis: Axis) -> i64 {
        if let Some(v) = self.vals.get(&(n, Q::Size(axis))) {
            return *v;
        }
        let v = self.guard((n, Q::Size(axis)), 0, |s| s.size_uncached(n, axis));
        let v = self.chk(n, if axis == Axis::X { "width" } else { "height" }, v);
        self.vals.insert((n, Q::Size(axis)), v);
        v
    }

    fn size_uncached(&mut self, n: usize, axis: Axis) -> i64 {
        let parent = self.parent_of(n);
        if self.is_slot(n) {
            return self.slot_natural(n, axis);
        }
        if !self.is_explicit(n) && !self.size_unset(n, axis) {
            // A size the author fixed needs no arrangement (and asking for one would be circular when
            // the child's other axis fits its content).
            if let Rule::Fixed(v) = self.rule(n, axis) {
                return self.clamp(n, axis, v);
            }
        }
        if !self.is_explicit(n) {
            // In-flow children take their size from the parent's arrangement.
            let plan = self.plan_of(parent);
            if let Some(r) = plan.child(n) {
                return r[axis.i() + 2];
            }
        }
        let raw = match self.rule(n, axis) {
            Rule::Fixed(v) => v,
            Rule::Fit { .. } => self.natural(n, axis),
            Rule::Fill => self.content_size(parent, axis, n),
            Rule::Percent(p) => pct(self.content_size(parent, axis, n), p),
            Rule::Rel(v) => {
                // Measured from the `at` coordinate (the anchor point), so size never depends on position.
                let from = self.at_coord(n, axis);
                let parent = self.parent_of(n);
                let target = self.value_local(n, parent, &v, axis);
                (target - from).max(0)
            }
        };
        self.clamp(n, axis, raw)
    }

    fn clamp(&mut self, n: usize, axis: Axis, v: i64) -> i64 {
        let parent = self.parent_of(n);
        let (min, max) = {
            let node = &self.nodes[n];
            (
                node.el.min_size.as_ref().map(|p| p[axis.i()].clone()),
                node.el.max_size.as_ref().map(|p| p[axis.i()].clone()),
            )
        };
        let eval = |s: &mut Self, v: &Option<Value>| -> Option<i64> {
            match v.as_ref()? {
                Value::Fixed(x) => Some(x.thousandths()),
                Value::Percent(p) => Some(pct(s.content_size(parent, axis, n), p.thousandths())),
                Value::Token(t) => Some(s.token(t)),
                _ => None,
            }
        };
        let hi = eval(self, &max);
        let lo = eval(self, &min);
        let mut r = v;
        if let Some(h) = hi {
            r = r.min(h);
        }
        if let Some(l) = lo {
            r = r.max(l);
        }
        r
    }

    /// The natural (fit) size of `n` on `axis`.
    fn natural(&mut self, n: usize, axis: Axis) -> i64 {
        if let Some(v) = self.vals.get(&(n, Q::Nat(axis))) {
            return *v;
        }
        let v = self.guard((n, Q::Nat(axis)), 0, |s| s.natural_uncached(n, axis));
        self.vals.insert((n, Q::Nat(axis)), v);
        v
    }

    fn natural_uncached(&mut self, n: usize, axis: Axis) -> i64 {
        if self.nodes[n].kind.is_some() {
            let (lo, hi) = self.bounds(n, axis);
            let children = hi.saturating_sub(lo);
            let mut bands = 0;
            // Slot content widens (or heightens) the container.
            let count = self.nodes[n].slots.len();
            for i in 0..count {
                let Some(node) = self.nodes[n].slots[i].node else {
                    continue;
                };
                let placement = self.nodes[n].slots[i].placement.clone();
                let pad = self.nodes[n].slots[i].pad;
                let across = match (placement.as_str(), axis) {
                    ("left" | "right", Axis::Y) => Some(pad[0] + pad[2]),
                    (
                        "top" | "bottom" | "top-left" | "top-right" | "bottom-left"
                        | "bottom-right",
                        Axis::X,
                    ) => Some(pad[1] + pad[3]),
                    _ => None,
                };
                if let Some(extra) = across {
                    let s = self.slot_natural(node, axis);
                    bands = bands.max(s + extra);
                }
            }
            // A band sits at the edge, so the padding does not add to it (contracts/swim-lanes.md S5).
            return children
                .saturating_add(self.content_inset(n, axis))
                .max(bands);
        }
        if self.nodes[n].table.is_some() {
            return self.table_natural(n, axis);
        }
        if let Some(s) = &self.nodes[n].sequence {
            let pad = self.nodes[n].pad;
            let inset = if axis == Axis::X {
                pad[1] + pad[3]
            } else {
                pad[0] + pad[2]
            };
            return s.size[axis.i()] + inset;
        }
        if matches!(self.nodes[n].el.body, Body::Icon { .. }) {
            return self.icon_natural(n, axis);
        }
        if let Body::Svg(svg) = &self.nodes[n].el.body {
            let loaded = self.loaded;
            let view = loaded
                .art(&svg.source)
                .and_then(|t| crate::svg::inspect(t).ok())
                .map_or([0, 0, ICON_SIDE, ICON_SIDE], |a| a.view);
            let pad = self.nodes[n].pad;
            let inset = if axis == Axis::X {
                pad[1] + pad[3]
            } else {
                pad[0] + pad[2]
            };
            return view[axis.i() + 2] + inset;
        }
        // Boxes and text.
        let pad = self.nodes[n].pad;
        let inset = if axis == Axis::X {
            pad[1] + pad[3]
        } else {
            pad[0] + pad[2]
        };
        let t = self.text_layout(n);
        let turned = self.turned(n);
        let tv = if self.nodes[n].zones.is_empty() {
            None
        } else {
            Some(self.zone_need(n, axis))
        };
        let tv = tv.unwrap_or_else(|| {
            t.map_or(0, |t| {
                // Turned text swaps its width and height (contracts/swim-lanes.md S1).
                if (axis == Axis::X) == turned {
                    t.height.thousandths()
                } else {
                    t.width.thousandths()
                }
            })
        });
        let mut raw = tv + inset;
        if (axis == Axis::Y) == turned {
            raw += self.lead_width(n);
        }
        if self.shape_of(n).0 == Shape::Diamond {
            raw *= 2; // the text fills the inscribed half-size rectangle
        }
        if self.cap_axis(n) == Some(axis) {
            // The text sits between the caps: size = text + 2 * cap, with cap = min(size, cross) / 6
            // (contract C5). Solving for size gives 1.5 * text, or text + cross / 3 once the cross
            // size is the smaller side.
            let other = if axis == Axis::X { Axis::Y } else { Axis::X };
            let cross = self.cap_cross(n, other);
            raw = if 3 * raw <= 2 * cross {
                rdiv(i128::from(3 * raw), 2)
            } else {
                raw + rdiv(i128::from(cross), 3)
            };
        }
        // `max-width` caps the width. A table wraps its columns to it instead.
        if axis == Axis::X && self.nodes[n].table.is_none() && self.nodes[n].sequence.is_none() {
            if let Some(m) = self.nodes[n].el.max_width.clone() {
                return raw.min(self.length(&m).max(0));
            }
        }
        raw
    }

    /// The cross size a cylinder's cap follows while its own size is being worked out. Asking for the
    /// arranged size would be circular for an in-flow child (the arrangement needs this size first),
    /// so a size that fits or is unset uses its natural size.
    fn cap_cross(&mut self, n: usize, other: Axis) -> i64 {
        match self.rule(n, other) {
            Rule::Fixed(v) => self.clamp(n, other, v),
            Rule::Fit { .. } => {
                let raw = self.natural(n, other);
                self.clamp(n, other, raw)
            }
            _ => self.size(n, other),
        }
    }

    /// The tight `(lo, hi)` bounds of container `n`'s content on `axis`, in its local coordinates
    /// (contract P2). In-flow children of `stack`, `flow` and `grid` start at the local origin; in
    /// `none` mode and for explicit children the rectangles themselves count, negative starts included.
    fn bounds(&mut self, n: usize, axis: Axis) -> (i64, i64) {
        let avail = self.natural_avail(n);
        let plan = self.plan(n, avail);
        let (mode, ..) = self.layout_of_node(n);
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        if !plan.rects.is_empty() {
            if mode == LayoutMode::None {
                for (_, r) in &plan.rects {
                    if self.spend(1) {
                        break;
                    }
                    lo = lo.min(r[axis.i()]);
                    hi = hi.max(r[axis.i()].saturating_add(r[axis.i() + 2]));
                }
            } else {
                lo = lo.min(0);
                hi = hi.max(plan.extent[axis.i()]);
            }
        }
        let explicit: Vec<usize> = self.nodes[n].explicit.clone();
        for c in explicit {
            if self.spend(1) {
                break;
            }
            let p = self.lpos(c, axis);
            let size = self.size(c, axis);
            lo = lo.min(p);
            hi = hi.max(p.saturating_add(size));
        }
        if lo > hi { (0, 0) } else { (lo, hi) }
    }

    /// True when `p` pans on `axis`: a container whose size on that axis is `fit` (contract P1).
    fn pans(&self, p: usize, axis: Axis) -> bool {
        p != 0 && self.nodes[p].kind.is_some() && matches!(self.rule(p, axis), Rule::Fit { .. })
    }

    /// How far container `p`'s local origin lies inside its content box on `axis`: `-lo` of the content
    /// bounds when `p` pans, otherwise 0 (contract P3).
    fn pan(&mut self, p: usize, axis: Axis) -> i64 {
        if !self.pans(p, axis) {
            return 0;
        }
        if let Some(v) = self.vals.get(&(p, Q::Pan(axis))) {
            return *v;
        }
        let v = self.guard((p, Q::Pan(axis)), 0, |s| -s.bounds(p, axis).0);
        self.vals.insert((p, Q::Pan(axis)), v);
        v
    }

    fn natural_avail(&mut self, n: usize) -> [Option<i64>; 2] {
        let mut out = [None, None];
        for axis in [Axis::X, Axis::Y] {
            if !matches!(self.rule(n, axis), Rule::Fit { .. }) {
                let s = match self.fill_estimate(n, axis) {
                    Some(e) => e,
                    None => self.size(n, axis),
                };
                out[axis.i()] = Some((s - self.content_inset(n, axis)).max(0));
            }
        }
        out
    }

    /// The size a `fill` child of a `stack` or `flow` will get on `axis`, estimated without arranging
    /// the parent (which is waiting for this child's fitted size on the other axis, so asking for the
    /// arrangement would be circular). On the cross axis it is the parent's content size, or the largest
    /// sibling when the parent fits; on the main axis it is an equal share of what the fixed and fitted
    /// siblings leave. `None` for anything else, which then reads its real size.
    fn fill_estimate(&mut self, n: usize, axis: Axis) -> Option<i64> {
        if self.is_explicit(n) || self.is_slot(n) || !matches!(self.rule(n, axis), Rule::Fill) {
            return None;
        }
        let parent = self.parent_of(n);
        let (mode, dir, gap, ..) = self.layout_of_node(parent);
        if !matches!(mode, LayoutMode::Stack | LayoutMode::Flow) {
            return None;
        }
        let main = if dir == Direction::Row {
            Axis::X
        } else {
            Axis::Y
        };
        let avail = if parent == 0 {
            self.canvas
                .map(|(w, h)| if axis == Axis::X { w } else { h })
        } else if self.pans(parent, axis) {
            None
        } else {
            Some((self.size(parent, axis) - self.content_inset(parent, axis)).max(0))
        };
        let siblings: Vec<usize> = self.nodes[parent].flow.clone();
        let (m0, m1) = self.margins(n, axis);
        let mut fixed = 0i64;
        let mut fills = 0i64;
        let mut widest = 0i64;
        for &sb in &siblings {
            if self.spend(1) {
                break;
            }
            let (s0, s1) = self.margins(sb, axis);
            let outer = match self.rule(sb, axis) {
                Rule::Fill => {
                    fills += 1;
                    s0 + s1
                }
                Rule::Fixed(v) => v + s0 + s1,
                Rule::Fit { .. } => self.natural(sb, axis) + s0 + s1,
                _ => s0 + s1,
            };
            fixed += outer;
            if !matches!(self.rule(sb, axis), Rule::Fill) {
                widest = widest.max(outer);
            }
        }
        let share = if axis == main {
            let count = i64::try_from(siblings.len()).unwrap_or(1);
            let gaps = gap * (count - 1).max(0);
            avail.map_or(0, |a| (a - fixed - gaps).max(0) / fills.max(1))
        } else {
            avail.unwrap_or(widest) - m0 - m1
        };
        Some(if axis == main { share } else { share.max(0) })
    }

    /// The text layout of a box or text element, wrapped at its definite width.
    fn text_layout(&mut self, n: usize) -> Option<Rc<TextLayout>> {
        if let Some(t) = self.texts.get(&n) {
            return t.clone();
        }
        let r = self.guard((n, Q::Text), None, |s| s.text_layout_uncached(n));
        self.texts.insert(n, r.clone());
        r
    }

    /// The width available to the text of box or text node `n`: the fixed width or the `max-width`,
    /// less the horizontal padding, in the shape's text area. `None` when neither is set.
    fn text_avail(&mut self, n: usize) -> Option<i64> {
        let (pad, maxw) = {
            let node = self.nodes.get(n)?;
            (node.pad, node.el.max_width.clone())
        };
        let inset = pad[1] + pad[3];
        // A diamond's text area is its inscribed rectangle: half the width (contract D6).
        let diamond = self.shape_of(n).0 == Shape::Diamond;
        let lying = self.shape_of(n).0 == Shape::CylinderHorizontal;
        // A lying cylinder's text sits between its caps (contract C5). The cap follows the smaller
        // side: the fixed height when there is one, otherwise the width.
        let cross = match self.rule(n, Axis::Y) {
            Rule::Fixed(h) => Some(h),
            _ => None,
        };
        let area = |w: i64| {
            if diamond {
                w / 2
            } else if lying {
                w - 2 * anchors::cylinder_cap(w, cross.unwrap_or(w))
            } else {
                w
            }
        };
        let mut avail: Option<i64> = None;
        if let Rule::Fixed(w) = self.rule(n, Axis::X) {
            avail = Some(area(w) - inset);
        }
        if let Some(m) = maxw {
            let m = area(self.length(&m)) - inset;
            avail = Some(avail.map_or(m, |a| a.min(m)));
        }
        if !self.turned(n) {
            let lead = self.lead_width(n);
            avail = avail.map(|a| a - lead);
        }
        avail
    }

    fn text_layout_uncached(&mut self, n: usize) -> Option<Rc<TextLayout>> {
        if !self.nodes.get(n)?.zones.is_empty() {
            // With several zones the center wraps with its row (feature 006).
            let all = self.zone_layouts(n);
            return all
                .iter()
                .find(|z| z.pos == Position::Center)
                .map(|z| Rc::clone(&z.layout));
        }
        let t = self.nodes.get(n)?.text.as_ref()?;
        let (font, size, lh, align, text_s) =
            (t.font, t.size, t.line_height, t.align, t.text.clone());
        let chars = text_s.chars().count() as u64;
        if self.spend(chars) {
            return None;
        }
        let avail = self.text_avail(n);
        let l = text::layout(
            &text_s,
            font,
            Num::from_thousandths(size),
            Num::from_thousandths(lh),
            avail.map(|a| Num::from_thousandths(a.max(0))),
            align,
        );
        Some(Rc::new(l))
    }

    // ---- plans ----

    fn plan_of(&mut self, p: usize) -> Rc<Plan> {
        if let Some(pl) = self.plans.get(&p) {
            return Rc::clone(pl);
        }
        let pl = self.guard((p, Q::Plan), Rc::new(Plan::default()), |s| {
            let cx = s.content_size_or_none(p, Axis::X);
            let cy = s.content_size_or_none(p, Axis::Y);
            let mut plan = s.plan(p, [cx, cy]);
            // Only the final, cached plan is queried by node. Keep flow order during planning.
            plan.rects.sort_unstable_by_key(|(node, _)| *node);
            Rc::new(plan)
        });
        self.plans.insert(p, Rc::clone(&pl));
        pl
    }

    fn content_size_or_none(&mut self, p: usize, axis: Axis) -> Option<i64> {
        if p == 0 {
            return self
                .canvas
                .map(|(w, h)| if axis == Axis::X { w } else { h });
        }
        Some(self.content_size(p, axis, p))
    }

    fn child_base(&mut self, c: usize, axis: Axis, avail: Option<i64>) -> Base {
        let parent = self.parent_of(c);
        self.guard((c, Q::Base(axis)), Base::Val(0), |s| {
            let (min, max) = {
                let node = &s.nodes[c];
                (
                    node.el.min_size.as_ref().map(|p| p[axis.i()].clone()),
                    node.el.max_size.as_ref().map(|p| p[axis.i()].clone()),
                )
            };
            let lim = |s: &mut Self, v: &Option<Value>| -> Option<i64> {
                match v.as_ref()? {
                    Value::Fixed(x) => Some(x.thousandths()),
                    Value::Percent(p) => {
                        Some(pct(s.content_size(parent, axis, c), p.thousandths()))
                    }
                    Value::Token(t) => Some(s.token(t)),
                    _ => None,
                }
            };
            match s.rule(c, axis) {
                Rule::Fill => Base::Fill {
                    min: lim(s, &min).unwrap_or(0),
                    max: lim(s, &max),
                },
                rule => {
                    let raw = match rule {
                        Rule::Fixed(v) => v,
                        Rule::Percent(p) => pct(s.content_size(parent, axis, c), p),
                        _ => s.natural(c, axis),
                    };
                    let _ = avail;
                    Base::Val(s.clamp(c, axis, raw))
                }
            }
        })
    }

    /// Arranges the in-flow children of `p` for the given available content size (None: unbounded).
    fn plan(&mut self, p: usize, avail: [Option<i64>; 2]) -> Plan {
        let (mode, dir, gap, align, justify, columns, _) = self.layout_of_node(p);
        let children: Vec<usize> = self.nodes[p].flow.clone();
        if children.is_empty() {
            return Plan::default();
        }
        match mode {
            LayoutMode::None => self.plan_none(&children, avail),
            LayoutMode::Stack | LayoutMode::Flow => {
                let main = if dir == Direction::Row {
                    Axis::X
                } else {
                    Axis::Y
                };
                self.plan_lines(
                    &children,
                    main,
                    gap,
                    align,
                    justify,
                    avail,
                    mode == LayoutMode::Flow,
                )
            }
            LayoutMode::Grid => self.plan_grid(&children, columns, gap, align, avail),
        }
    }

    fn margins(&self, c: usize, axis: Axis) -> (i64, i64) {
        let m = self.nodes[c].margin;
        if axis == Axis::X {
            (m[3], m[1])
        } else {
            (m[0], m[2])
        }
    }

    fn plan_none(&mut self, children: &[usize], avail: [Option<i64>; 2]) -> Plan {
        let mut plan = Plan::default();
        for &c in children {
            let mut r = [0i64; 4];
            for axis in [Axis::X, Axis::Y] {
                let size = match self.child_base(c, axis, avail[axis.i()]) {
                    Base::Val(v) => v,
                    Base::Fill { min, max } => {
                        let mut v = avail[axis.i()].unwrap_or(min).max(min);
                        if let Some(m) = max {
                            v = v.min(m);
                        }
                        v
                    }
                };
                r[axis.i() + 2] = size;
                // With no `at` the anchor point sits at the container's local origin (contract A4).
                r[axis.i()] = -self.anchor_offset(c, axis, size);
                plan.extent[axis.i()] = plan.extent[axis.i()].max(size);
            }
            plan.rects.push((c, r));
        }
        plan
    }

    /// Shares `available` among fill children (L3). Returns each fill child's size, by index.
    fn distribute(fills: &[(i64, Option<i64>)], available: i64) -> Vec<i64> {
        let k = fills.len();
        let mut size: Vec<Option<i64>> = vec![None; k];
        for _ in 0..=k {
            let frozen: i64 = size.iter().flatten().sum();
            let active: Vec<usize> = (0..k).filter(|i| size[*i].is_none()).collect();
            if active.is_empty() {
                break;
            }
            let rem_avail = available - frozen;
            if rem_avail <= 0 {
                for i in active {
                    size[i] = Some(fills[i].0);
                }
                break;
            }
            let kk = i64::try_from(active.len()).unwrap_or(1);
            let share = rem_avail / kk;
            let mut leftover = rem_avail - share * kk;
            let mut tentative = Vec::new();
            for &i in &active {
                let extra = i64::from(leftover > 0);
                leftover -= extra;
                tentative.push((i, share + extra));
            }
            let mut violated = false;
            for &(i, t) in &tentative {
                let (min, max) = fills[i];
                if t < min {
                    size[i] = Some(min);
                    violated = true;
                } else if max.is_some_and(|m| t > m) {
                    size[i] = max;
                    violated = true;
                }
            }
            if !violated {
                for (i, t) in tentative {
                    size[i] = Some(t);
                }
                break;
            }
        }
        size.into_iter().map(|s| s.unwrap_or(0)).collect()
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn plan_lines(
        &mut self,
        children: &[usize],
        main: Axis,
        gap: i64,
        align: Align,
        justify: Justify,
        avail: [Option<i64>; 2],
        wrap: bool,
    ) -> Plan {
        let cross = main.other();
        let avail_main = avail[main.i()];
        let avail_cross = avail[cross.i()];
        let mut items = Vec::new();
        for &c in children {
            let mb = self.child_base(c, main, avail_main);
            let cb = self.child_base(c, cross, avail_cross);
            let cross_unset = self.size_unset(c, cross);
            items.push(Item {
                c,
                main: mb,
                cross: cb,
                mm: self.margins(c, main),
                cm: self.margins(c, cross),
                cross_unset,
            });
        }
        // The gap after item `i`: the container gap, or more where a connector label needs room.
        let mut between: Vec<i64> = Vec::new();
        for w in items.windows(2) {
            let extra = self.connector_gap(w[0].c, w[1].c, main);
            between.push(gap.max(extra));
        }
        let outer_main = |it: &Item| -> i64 {
            let v = match it.main {
                Base::Val(v) => v,
                Base::Fill { min, .. } => min,
            };
            v + it.mm.0 + it.mm.1
        };
        // Break into lines.
        let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
        if wrap {
            if let Some(am) = avail_main {
                let mut cur = 0i64;
                for (i, it) in items.iter().enumerate() {
                    let cur_line = lines.last().map_or(0, Vec::len);
                    let need = if cur_line == 0 {
                        outer_main(it)
                    } else {
                        cur + between.get(i.wrapping_sub(1)).copied().unwrap_or(gap)
                            + outer_main(it)
                    };
                    if cur_line > 0 && need > am {
                        lines.push(Vec::new());
                        cur = outer_main(it);
                    } else {
                        cur = need;
                    }
                    if let Some(l) = lines.last_mut() {
                        l.push(i);
                    }
                }
            } else {
                lines[0] = (0..items.len()).collect();
            }
        } else {
            lines[0] = (0..items.len()).collect();
        }
        let mut plan = Plan::default();
        let mut cross_cursor = 0i64;
        let mut max_main = 0i64;
        let mut first_line = true;
        let line_count = lines.len();
        for line in &lines {
            if !first_line {
                cross_cursor += gap;
            }
            first_line = false;
            // Fill distribution for this line.
            let n = line.len();
            let gaps: i64 = line
                .iter()
                .take(n.saturating_sub(1))
                .map(|&i| between.get(i).copied().unwrap_or(gap))
                .sum();
            let mut sizes: Vec<i64> = Vec::new();
            let mut fills: Vec<(usize, (i64, Option<i64>))> = Vec::new();
            let mut fixed_total = gaps;
            for &i in line {
                let it = &items[i];
                match it.main {
                    Base::Val(v) => {
                        sizes.push(v);
                        fixed_total += v + it.mm.0 + it.mm.1;
                    }
                    Base::Fill { min, max } => {
                        sizes.push(min);
                        fills.push((sizes.len() - 1, (min, max)));
                        fixed_total += it.mm.0 + it.mm.1;
                    }
                }
            }
            if let Some(am) = avail_main {
                let available = am - fixed_total;
                let lims: Vec<(i64, Option<i64>)> = fills.iter().map(|f| f.1).collect();
                let got = Self::distribute(&lims, available);
                for ((slot, _), v) in fills.iter().zip(got) {
                    sizes[*slot] = v;
                }
            }
            let total: i64 = sizes.iter().sum::<i64>()
                + line
                    .iter()
                    .map(|&i| items[i].mm.0 + items[i].mm.1)
                    .sum::<i64>()
                + gaps;
            max_main = max_main.max(total);
            // Justify (bounded main axis only).
            let (mut start, mut extra_gaps) = (0i64, vec![0i64; n.saturating_sub(1)]);
            if let Some(am) = avail_main {
                let free = am - total;
                if free > 0 {
                    match justify {
                        Justify::Start => {}
                        Justify::Center => start = rdiv(i128::from(free), 2),
                        Justify::End => start = free,
                        Justify::SpaceBetween => {
                            if n > 1 {
                                let g = i64::try_from(n - 1).unwrap_or(1);
                                let share = free / g;
                                let mut left = free - share * g;
                                for e in &mut extra_gaps {
                                    let one = i64::from(left > 0);
                                    left -= one;
                                    *e = share + one;
                                }
                            }
                        }
                    }
                }
            }
            // Cross size of the line.
            let mut thickness = 0i64;
            for &i in line {
                let it = &items[i];
                let v = match it.cross {
                    Base::Val(v) => v,
                    Base::Fill { min, .. } => min,
                };
                thickness = thickness.max(v + it.cm.0 + it.cm.1);
            }
            if line_count == 1 {
                if let Some(ac) = avail_cross {
                    thickness = ac;
                }
            }
            let mut cursor = start;
            for (pos, &i) in line.iter().enumerate() {
                let it = &items[i];
                cursor += it.mm.0;
                let msize = sizes[pos];
                let stretch = align == Align::Stretch && it.cross_unset;
                let csize = match it.cross {
                    Base::Fill { min, max } => {
                        let mut v = (thickness - it.cm.0 - it.cm.1).max(min);
                        if let Some(m) = max {
                            v = v.min(m);
                        }
                        v
                    }
                    Base::Val(v) if stretch => {
                        let t = (thickness - it.cm.0 - it.cm.1).max(v);
                        self.clamp(it.c, cross, t)
                    }
                    Base::Val(v) => v,
                };
                let outer_c = csize + it.cm.0 + it.cm.1;
                let cpos = cross_cursor
                    + it.cm.0
                    + match align {
                        Align::Start | Align::Stretch => 0,
                        Align::Center => rdiv(i128::from(thickness - outer_c), 2),
                        Align::End => thickness - outer_c,
                    };
                let mut r = [0i64; 4];
                r[main.i()] = cursor;
                r[cross.i()] = cpos;
                r[main.i() + 2] = msize;
                r[cross.i() + 2] = csize;
                plan.rects.push((it.c, r));
                cursor += msize
                    + it.mm.1
                    + between.get(i).copied().unwrap_or(gap)
                    + extra_gaps.get(pos).copied().unwrap_or(0);
            }
            cross_cursor += thickness;
        }
        plan.extent[main.i()] = max_main;
        plan.extent[cross.i()] = cross_cursor;
        plan
    }

    fn plan_grid(
        &mut self,
        children: &[usize],
        columns: usize,
        gap: i64,
        align: Align,
        avail: [Option<i64>; 2],
    ) -> Plan {
        let cols = columns.max(1);
        let rows = children.len().div_ceil(cols);
        let mut col_w = vec![0i64; cols];
        let mut row_h = vec![0i64; rows];
        let mut bases: Vec<[Base; 2]> = Vec::new();
        for (i, &c) in children.iter().enumerate() {
            let bx = self.child_base(c, Axis::X, avail[0]);
            let by = self.child_base(c, Axis::Y, avail[1]);
            let v = |b: Base| match b {
                Base::Val(v) => v,
                Base::Fill { min, .. } => min,
            };
            let (mx, my) = (self.margins(c, Axis::X), self.margins(c, Axis::Y));
            col_w[i % cols] = col_w[i % cols].max(v(bx) + mx.0 + mx.1);
            row_h[i / cols] = row_h[i / cols].max(v(by) + my.0 + my.1);
            bases.push([bx, by]);
        }
        let mut plan = Plan::default();
        let mut x0 = vec![0i64; cols];
        for j in 1..cols {
            x0[j] = x0[j - 1] + col_w[j - 1] + gap;
        }
        let mut y0 = vec![0i64; rows];
        for i in 1..rows {
            y0[i] = y0[i - 1] + row_h[i - 1] + gap;
        }
        for (i, &c) in children.iter().enumerate() {
            let (cj, ri) = (i % cols, i / cols);
            let cell = [col_w[cj], row_h[ri]];
            let origin = [x0[cj], y0[ri]];
            let mut r = [0i64; 4];
            for axis in [Axis::X, Axis::Y] {
                let a = axis.i();
                let m = self.margins(c, axis);
                let outer_cell = cell[a];
                let size = match bases[i][a] {
                    Base::Fill { min, max } => {
                        let mut v = (outer_cell - m.0 - m.1).max(min);
                        if let Some(x) = max {
                            v = v.min(x);
                        }
                        v
                    }
                    Base::Val(v) => {
                        let unset = self.size_unset(c, axis);
                        if align == Align::Stretch && unset {
                            self.clamp(c, axis, (outer_cell - m.0 - m.1).max(v))
                        } else {
                            v
                        }
                    }
                };
                let outer = size + m.0 + m.1;
                let off = match align {
                    Align::Start | Align::Stretch => 0,
                    Align::Center => rdiv(i128::from(outer_cell - outer), 2),
                    Align::End => outer_cell - outer,
                };
                r[a] = origin[a] + m.0 + off;
                r[a + 2] = size;
            }
            plan.rects.push((c, r));
        }
        plan.extent[0] =
            col_w.iter().sum::<i64>() + gap * i64::try_from(cols.saturating_sub(1)).unwrap_or(0);
        plan.extent[1] =
            row_h.iter().sum::<i64>() + gap * i64::try_from(rows.saturating_sub(1)).unwrap_or(0);
        plan
    }

    // ---- positions ----

    /// The position of `n` in its parent's content box.
    pub fn pos(&mut self, n: usize, axis: Axis) -> i64 {
        if let Some(v) = self.vals.get(&(n, Q::Pos(axis))) {
            return *v;
        }
        let v = self.guard((n, Q::Pos(axis)), 0, |s| s.pos_uncached(n, axis));
        let v = self.chk(
            n,
            if axis == Axis::X {
                "x position"
            } else {
                "y position"
            },
            v,
        );
        self.vals.insert((n, Q::Pos(axis)), v);
        v
    }

    fn pos_uncached(&mut self, n: usize, axis: Axis) -> i64 {
        let parent = self.parent_of(n);
        if self.is_slot(n) {
            return self.slot_node_pos(n, axis);
        }
        let local = self.lpos(n, axis);
        local.saturating_add(self.pan(parent, axis))
    }

    /// The position of `n` in its parent's local coordinates (before the parent's pan is added).
    fn lpos(&mut self, n: usize, axis: Axis) -> i64 {
        if let Some(v) = self.vals.get(&(n, Q::LPos(axis))) {
            return *v;
        }
        let v = self.guard((n, Q::LPos(axis)), 0, |s| s.lpos_uncached(n, axis));
        self.vals.insert((n, Q::LPos(axis)), v);
        v
    }

    fn lpos_uncached(&mut self, n: usize, axis: Axis) -> i64 {
        let parent = self.parent_of(n);
        if self.nodes[n].el.at.is_some() {
            // The anchor point of the box is at `at`.
            let at = self.at_coord(n, axis);
            let size = self.size(n, axis);
            return at - self.anchor_offset(n, axis, size);
        }
        let plan = self.plan_of(parent);
        plan.child(n).map_or(0, |r| r[axis.i()])
    }

    /// The distance from the start of `n`'s box to its anchor point on `axis`, for a box of `size`
    /// (contract A2): 0 for `start`, half the size for `center` (half away from zero), the size for `end`.
    fn anchor_offset(&self, n: usize, axis: Axis, size: i64) -> i64 {
        let place = self
            .nodes
            .get(n)
            .and_then(|node| node.el.anchor)
            .map_or(Place::Center, |a| a[axis.i()]);
        match place {
            Place::Start => 0,
            Place::End => size,
            _ => rdiv(i128::from(size), 2),
        }
    }

    /// The coordinate of `n`'s anchor point on `axis`, in its parent's content box: the value of `at`,
    /// or 0 (the container's local origin) when the element has no `at`.
    fn at_coord(&mut self, n: usize, axis: Axis) -> i64 {
        let parent = self.parent_of(n);
        let Some(at) = self.nodes[n].el.at.clone() else {
            return 0;
        };
        match &at[axis.i()] {
            Value::Fixed(v) => v.thousandths(),
            Value::Percent(p) => pct(self.content_size(parent, axis, n), p.thousandths()),
            Value::Token(t) => self.token(t),
            v @ Value::Relative { .. } => self.value_local(n, parent, v, axis),
            _ => 0,
        }
    }

    /// The absolute origin of `n`'s border box.
    pub fn abs(&mut self, n: usize, axis: Axis) -> i64 {
        if n == 0 {
            return 0;
        }
        if let Some(v) = self.vals.get(&(n, Q::Abs(axis))) {
            return *v;
        }
        let v = self.guard((n, Q::Abs(axis)), 0, |s| {
            let parent = s.parent_of(n);
            let base = s.abs(parent, axis);
            if s.is_slot(n) {
                return base + s.pos(n, axis);
            }
            let off = if parent == 0 {
                0
            } else {
                s.content_offset(parent, axis)
            };
            base + off + s.pos(n, axis)
        });
        let v = self.chk(
            n,
            if axis == Axis::X {
                "absolute x"
            } else {
                "absolute y"
            },
            v,
        );
        self.vals.insert((n, Q::Abs(axis)), v);
        v
    }

    /// The coordinate on `axis`, in `parent`'s local coordinates, of the anchor a relative value names.
    ///
    /// A target inside `parent` (a sibling or a descendant of one) is measured in the local space
    /// directly, so it never depends on `parent`'s own position or pan (contract P4). Any other target
    /// is measured in diagram space and converted with `parent`'s origin, which makes a reference from
    /// a panning axis to an outside element a `layout.cycle`.
    fn value_local(&mut self, asker: usize, parent: usize, v: &Value, axis: Axis) -> i64 {
        let Value::Relative { target, offset } = v else {
            return 0;
        };
        let Some(t) = self.node_ids.get(&target.id).copied() else {
            return 0;
        };
        let local = self.local_origin(t, parent);
        if local.is_none() && self.pans(parent, axis) && self.is_ancestor_or_self(t, parent) {
            // The container's own edge, on an axis its content decides: it depends on itself.
            self.push_cycle(&[asker, t]);
            return 0;
        }
        let (rect, converted) = match local {
            Some([x, y]) => ([x, y], false),
            None => ([self.abs(t, Axis::X), self.abs(t, Axis::Y)], true),
        };
        let (w, h) = (self.size(t, Axis::X), self.size(t, Axis::Y));
        let part = target.parts.last().map_or("center", String::as_str);
        let (shape, radius) = self.shape_of(t);
        let r = [rect[0], rect[1], w, h];
        let p = anchors::anchor(shape, r, radius, part)
            .or_else(|| {
                let found = self.art_anchors(t, r).into_iter().find(|(a, _)| a == part);
                found.map(|(_, p)| p)
            })
            .or_else(|| anchors::anchor(Shape::Rectangle, r, 0, part))
            .unwrap_or_else(|| [r[0] + rdiv(i128::from(w), 2), r[1] + rdiv(i128::from(h), 2)]);
        let mut c = if axis == Axis::X { p[0] } else { p[1] };
        if let Some(o) = offset {
            let amt = match &o.amount {
                crate::value::Amount::Fixed(f) => f.thousandths(),
                crate::value::Amount::Token(t) => self.token(t),
            };
            c += if o.negative { -amt } else { amt };
        }
        if converted {
            let origin =
                self.abs(parent, axis) + self.content_offset(parent, axis) + self.pan(parent, axis);
            c -= origin;
        }
        c
    }

    /// The coordinate on `axis`, in diagram space, of the anchor a relative value names.
    fn value_coord(&mut self, asker: usize, v: &Value, axis: Axis) -> i64 {
        self.value_local(asker, 0, v, axis)
    }

    /// True when `t` is `n` or one of its ancestors.
    fn is_ancestor_or_self(&self, t: usize, n: usize) -> bool {
        let mut c = n;
        loop {
            if c == t {
                return true;
            }
            if c == 0 {
                return false;
            }
            c = self.parent_of(c);
        }
    }

    /// The top-left corner of `t`'s box in `parent`'s local coordinates, when `t` is a (non-slot)
    /// descendant of `parent`; `None` otherwise (including `t == parent`).
    fn local_origin(&mut self, t: usize, parent: usize) -> Option<[i64; 2]> {
        let mut chain = vec![t];
        let mut c = t;
        loop {
            if self.is_slot(c) {
                return None;
            }
            let up = self.parent_of(c);
            if up == parent {
                break;
            }
            if up == 0 {
                return None;
            }
            chain.push(up);
            c = up;
        }
        let mut out = [0i64; 2];
        for axis in [Axis::X, Axis::Y] {
            let mut acc = 0i64;
            let mut prev: Option<usize> = None;
            for &node in chain.iter().rev() {
                if self.spend(1) {
                    return None;
                }
                if let Some(pv) = prev {
                    acc += self.content_offset(pv, axis) + self.pan(pv, axis);
                }
                acc += self.lpos(node, axis);
                prev = Some(node);
            }
            out[axis.i()] = acc;
        }
        Some(out)
    }

    // ---- slot placement ----

    /// The band rectangles of container `p`, relative to its box origin, with the slot name.
    fn bands(&mut self, p: usize) -> Vec<(usize, [i64; 4])> {
        let (w, h) = (self.size(p, Axis::X), self.size(p, Axis::Y));
        // Bands start at the border edge (contracts/swim-lanes.md S5).
        let mut rem = [0, 0, w.max(0), h.max(0)];
        let mut out = Vec::new();
        let count = self.nodes[p].slots.len();
        for i in 0..count {
            let placement = self.nodes[p].slots[i].placement.clone();
            let Some(t) = self.slot_thickness(p, i) else {
                if placement == "border" && self.nodes[p].slots[i].node.is_some() {
                    let node = self.nodes[p].slots[i].node.unwrap_or(0);
                    let th = self.slot_natural(node, Axis::Y);
                    out.push((i, [0, -rdiv(i128::from(th), 2), w, th]));
                }
                continue;
            };
            let band = match placement.as_str() {
                "top" | "top-left" | "top-right" => {
                    let b = [rem[0], rem[1], rem[2], t];
                    rem[1] += t;
                    rem[3] = (rem[3] - t).max(0);
                    b
                }
                "bottom" | "bottom-left" | "bottom-right" => {
                    rem[3] = (rem[3] - t).max(0);
                    [rem[0], rem[1] + rem[3], rem[2], t]
                }
                "left" => {
                    let b = [rem[0], rem[1], t, rem[3]];
                    rem[0] += t;
                    rem[2] = (rem[2] - t).max(0);
                    b
                }
                _ => {
                    rem[2] = (rem[2] - t).max(0);
                    [rem[0] + rem[2], rem[1], t, rem[3]]
                }
            };
            out.push((i, band));
        }
        out
    }

    fn slot_band(&mut self, node: usize) -> Option<([i64; 4], usize, usize)> {
        let p = self.parent_of(node);
        let bands = self.bands(p);
        let i = self.nodes[p]
            .slots
            .iter()
            .position(|s| s.node == Some(node))?;
        bands.iter().find(|(k, _)| *k == i).map(|(_, b)| (*b, p, i))
    }

    fn slot_node_pos(&mut self, node: usize, axis: Axis) -> i64 {
        let Some((band, p, i)) = self.slot_band(node) else {
            return 0;
        };
        let spec_pad = self.nodes[p].slots[i].pad;
        let placement = self.nodes[p].slots[i].placement.clone();
        let align = self.nodes[p].slots[i]
            .align
            .unwrap_or(match placement.as_str() {
                "top-left" | "bottom-left" | "left" | "right" => Align::Start,
                "top-right" | "bottom-right" => Align::End,
                _ => Align::Center,
            });
        let (w, h) = (self.size(node, Axis::X), self.size(node, Axis::Y));
        let vertical_band = !matches!(placement.as_str(), "left" | "right");
        let [bx, by, bw, bh] = band;
        let [top, right, bottom, left] = spec_pad;
        let center_x = bx + rdiv(i128::from(bw - w + left - right), 2);
        let center_y = by + rdiv(i128::from(bh - h + top - bottom), 2);
        match (axis, vertical_band) {
            (Axis::X, true) => match align {
                Align::Start | Align::Stretch => bx + left,
                Align::Center => center_x,
                Align::End => bx + bw - w - right,
            },
            (Axis::Y, true) => center_y,
            (Axis::X, false) => center_x,
            (Axis::Y, false) => match align {
                Align::Start | Align::Stretch => by + top,
                Align::Center => center_y,
                Align::End => by + bh - h - bottom,
            },
        }
    }

    // ---- output ----

    /// True for slot content whose theme layout sets `direction: column`.
    fn turned(&self, n: usize) -> bool {
        if !self.is_slot(n) {
            return false;
        }
        let p = self.parent_of(n);
        self.nodes
            .get(p)
            .is_some_and(|node| node.slots.iter().any(|s| s.node == Some(n) && s.turned))
    }

    /// The icon square, then the caption below it, inside the padding.
    fn icon_natural(&mut self, n: usize, axis: Axis) -> i64 {
        let pad = self.nodes[n].pad;
        let gap = self.icon_gap(n);
        let caption = self
            .text_layout(n)
            .map(|t| [t.width.thousandths(), t.height.thousandths()]);
        match (axis, caption) {
            (Axis::X, c) => c.map_or(ICON_SIDE, |c| c[0].max(ICON_SIDE)) + pad[1] + pad[3],
            (Axis::Y, c) => ICON_SIDE + c.map_or(0, |c| c[1] + gap) + pad[0] + pad[2],
        }
    }

    fn icon_gap(&self, n: usize) -> i64 {
        self.nodes
            .get(n)
            .and_then(|node| num_of(&node.style, "text.gap"))
            .unwrap_or(4_000)
    }

    /// The square an icon is drawn in, and the rectangle left below it for the caption.
    fn icon_box(&mut self, n: usize, content: [i64; 4]) -> Option<(IconGeometry, [i64; 4])> {
        let Body::Icon { icon, .. } = &self.nodes.get(n)?.el.body else {
            return None;
        };
        let name = icon.clone();
        let [x, y, w, h] = content;
        let below = self
            .text_layout(n)
            .map_or(0, |t| t.height.thousandths() + self.icon_gap(n));
        let side = w.min(h - below).max(0);
        let top = y + (h - below - side) / 2;
        let geometry = IconGeometry {
            name,
            r#box: Self::rect(x + (w - side) / 2, top, side, side),
        };
        let caption = [x, top + side + self.icon_gap(n), w, below];
        Some((geometry, caption))
    }

    /// The icon square of node `n` in diagram space, for an `icon` element.
    fn icon_square(&mut self, n: usize) -> Option<[i64; 4]> {
        let pad = self.nodes.get(n)?.pad;
        let (x, y) = (self.abs(n, Axis::X), self.abs(n, Axis::Y));
        let (w, h) = (self.size(n, Axis::X), self.size(n, Axis::Y));
        let content = [
            x + pad[3],
            y + pad[0],
            (w - pad[1] - pad[3]).max(0),
            (h - pad[0] - pad[2]).max(0),
        ];
        let (icon, _) = self.icon_box(n, content)?;
        let r = icon.r#box;
        Some([r.x, r.y, r.w, r.h].map(Num::thousandths))
    }

    /// The room the leading icon of `n` takes along the line of its text: the icon, which is as
    /// tall as a line, and the gap after it.
    fn lead_width(&mut self, n: usize) -> i64 {
        let Some(node) = self.nodes.get(n) else {
            return 0;
        };
        match (&node.lead, &node.text) {
            (Some(_), Some(t)) => line_side(t.size, t.line_height) + LEAD_GAP,
            _ => 0,
        }
    }

    /// The text block of `n` in `content`, with room made for its leading icon, and that icon.
    fn led_text(&mut self, n: usize, content: [i64; 4]) -> (Option<TextBox>, Option<IconGeometry>) {
        let lead = self.lead_width(n);
        if lead == 0 {
            return (self.text_box(n, content), None);
        }
        let turned = self.turned(n);
        let [x, y, w, h] = content;
        let rest = if turned {
            // Turned text reads upward, so the icon that leads it goes below.
            [x, y, w, (h - lead).max(0)]
        } else {
            [x + lead, y, (w - lead).max(0), h]
        };
        let text = self.text_box(n, rest);
        let side = lead - LEAD_GAP;
        let icon = text.as_ref().and_then(|t| {
            let node = self.nodes.get(n)?;
            let (tx, ty) = (t.at.x.thousandths(), t.at.y.thousandths());
            let (tw, th) = (t.width.thousandths(), t.height.thousandths());
            let (ix, iy) = if turned {
                // The turned block covers height by width.
                (tx + (th - side) / 2, ty + tw + lead - side)
            } else {
                (tx - lead, ty)
            };
            Some(IconGeometry {
                name: node.lead.clone()?,
                r#box: Self::rect(ix, iy, side, side),
            })
        });
        (text, icon)
    }

    fn text_box(&mut self, n: usize, content: [i64; 4]) -> Option<TextBox> {
        let l = self.text_layout(n)?;
        if self.turned(n) {
            // The turned block covers (height x width) and is centered in its content rectangle.
            let (w, h) = (l.height.thousandths(), l.width.thousandths());
            let at = Point {
                x: Num::from_thousandths(content[0] + rdiv(i128::from(content[2] - w), 2)),
                y: Num::from_thousandths(content[1] + rdiv(i128::from(content[3] - h), 2)),
            };
            let t = self.nodes[n].text.as_ref()?;
            let (font, substituted) = (t.font, t.substituted);
            let mut b = (*l).clone().into_box(at, font, substituted);
            b.rotate = 270;
            return Some(b);
        }
        let t = self.nodes[n].text.as_ref()?;
        let (align, valign, font, substituted) = (t.align, t.valign, t.font, t.substituted);
        let (bw, bh) = (l.width.thousandths(), l.height.thousandths());
        let x = match align {
            text::Align::Start => content[0],
            text::Align::Center => content[0] + rdiv(i128::from(content[2] - bw), 2),
            text::Align::End => content[0] + content[2] - bw,
        };
        let y = match valign {
            VAlign::Top => content[1],
            VAlign::Middle => content[1] + rdiv(i128::from(content[3] - bh), 2),
            VAlign::Bottom => content[1] + content[3] - bh,
        };
        let at = Point {
            x: Num::from_thousandths(x),
            y: Num::from_thousandths(y),
        };
        Some((*l).clone().into_box(at, font, substituted))
    }

    fn rect(x: i64, y: i64, w: i64, h: i64) -> Rect {
        Rect {
            x: Num::from_thousandths(x),
            y: Num::from_thousandths(y),
            w: Num::from_thousandths(w),
            h: Num::from_thousandths(h),
        }
    }

    /// Resolves every node, reports warnings, and returns the geometry of every element.
    pub fn finish(&mut self) -> BTreeMap<String, ElementGeometry> {
        self.finish_with_anchors(true)
    }
    pub(super) fn finish_with_anchors(
        &mut self,
        publish: bool,
    ) -> BTreeMap<String, ElementGeometry> {
        let mut out = BTreeMap::new();
        let total = self.nodes.len();
        // Evaluate everything first so all cycles and overflows are found.
        for n in 1..total {
            if self.spend(1) {
                return out;
            }
            for axis in [Axis::X, Axis::Y] {
                let _ = self.size(n, axis);
                let _ = self.pos(n, axis);
                let _ = self.abs(n, axis);
            }
        }
        for n in 1..total {
            let Some(id) = self.nodes[n].id else { continue };
            let (x, y) = (self.pos(n, Axis::X), self.pos(n, Axis::Y));
            let (w, h) = (self.size(n, Axis::X), self.size(n, Axis::Y));
            let (ax, ay) = (self.abs(n, Axis::X), self.abs(n, Axis::Y));
            let off = [
                self.content_offset(n, Axis::X),
                self.content_offset(n, Axis::Y),
            ];
            let inset = [
                self.content_inset(n, Axis::X),
                self.content_inset(n, Axis::Y),
            ];
            let content = [
                ax + off[0],
                ay + off[1],
                (w - inset[0]).max(0),
                (h - inset[1]).max(0),
            ];
            let mut slots = BTreeMap::new();
            if self.nodes[n].kind.is_some() {
                for (i, band) in self.bands(n) {
                    let name = self.nodes[n].slots[i].name.clone();
                    let (text, icon) = self.nodes[n].slots[i].node.map_or((None, None), |sn| {
                        let (sx, sy) = (self.abs(sn, Axis::X), self.abs(sn, Axis::Y));
                        let (sw, sh) = (self.size(sn, Axis::X), self.size(sn, Axis::Y));
                        self.led_text(sn, [sx, sy, sw, sh])
                    });
                    slots.insert(
                        name,
                        SlotGeometry {
                            r#box: Self::rect(ax + band[0], ay + band[1], band[2], band[3]),
                            text,
                            icon,
                        },
                    );
                }
            }
            let pad = self.nodes[n].pad;
            let mut text_content = [
                ax + pad[3],
                ay + pad[0],
                (w - pad[1] - pad[3]).max(0),
                (h - pad[0] - pad[2]).max(0),
            ];
            // A cylinder's text lives in the body beside its end face (contract C5).
            match self.cap_axis(n) {
                Some(Axis::Y) => {
                    let face = 2 * anchors::cylinder_cap(w, h);
                    text_content[1] += face;
                    text_content[3] = (text_content[3] - face).max(0);
                }
                Some(Axis::X) => {
                    let face = 2 * anchors::cylinder_cap(w, h);
                    text_content[0] += face;
                    text_content[2] = (text_content[2] - face).max(0);
                }
                None => {}
            }
            let mut caption_content = text_content;
            let mut icon = self.icon_box(n, text_content).map(|(icon, below)| {
                caption_content = below;
                icon
            });
            let (text, texts) = if self.nodes[n].zones.is_empty() {
                let (t, led) = self.led_text(n, caption_content);
                icon = icon.or(led);
                let published = self.nodes[n].texts_published;
                let texts = match (&t, published) {
                    (Some(t), true) => {
                        BTreeMap::from([(Position::Center.as_str().to_string(), t.clone())])
                    }
                    _ => BTreeMap::new(),
                };
                (t, texts)
            } else {
                let boxes = self.zone_boxes(n, text_content);
                let center = boxes
                    .iter()
                    .find(|(p, _)| *p == Position::Center)
                    .map(|(_, b)| b.clone());
                let texts = boxes
                    .into_iter()
                    .map(|(p, b)| (p.as_str().to_string(), b))
                    .collect();
                (center, texts)
            };
            let icon = icon.or_else(|| self.title_icon(n));
            let clipped = self.layout_of_node(n).6;
            let placed = self.compute_badges(n, [ax, ay, w, h]);
            let geometry_badges = placed
                .iter()
                .map(|b| (b.pos.as_str().to_string(), b.geometry()))
                .collect();
            if !placed.is_empty() {
                // Every text of the box counts, the zones as well as the center.
                let blocks: Vec<&TextBox> = if texts.is_empty() {
                    text.iter().collect()
                } else {
                    texts.values().collect()
                };
                self.badge_overlaps(n, &placed, &blocks);
                self.badges.insert(n, placed);
            }
            let origin = self.nodes[n].kind.is_some().then(|| Point {
                x: Num::from_thousandths(ax + off[0] + self.pan(n, Axis::X)),
                y: Num::from_thousandths(ay + off[1] + self.pan(n, Axis::Y)),
            });
            out.insert(
                id.to_string(),
                ElementGeometry {
                    r#box: Self::rect(x, y, w, h),
                    abs: Self::rect(ax, ay, w, h),
                    content: Self::rect(content[0], content[1], content[2], content[3]),
                    slots,
                    text,
                    texts,
                    clipped: self.nodes[n].kind.is_some() && clipped,
                    anchors: if publish {
                        self.published_anchors(n, [ax, ay, w, h])
                    } else {
                        BTreeMap::new()
                    },
                    origin,
                    icon,
                    badges: geometry_badges,
                    table: self.table_geometry(n).map(|t| (*t).clone()),
                    sequence: self.nodes[n]
                        .sequence
                        .as_ref()
                        .map(|s| s.at([content[0], content[1]])),
                },
            );
        }
        self.warnings();
        out
    }

    fn warnings(&mut self) {
        let total = self.nodes.len();
        for n in 1..total {
            if self.is_slot(n) {
                continue;
            }
            // Children outside their parent's content box.
            let parent = self.parent_of(n);
            if parent != 0 || self.canvas.is_some() {
                let clip = parent != 0 && self.layout_of_node(parent).6;
                if !clip {
                    let (x, y) = (self.pos(n, Axis::X), self.pos(n, Axis::Y));
                    let (w, h) = (self.size(n, Axis::X), self.size(n, Axis::Y));
                    let cw = self.content_size(parent, Axis::X, n);
                    let ch = self.content_size(parent, Axis::Y, n);
                    let out_x = !self.pans(parent, Axis::X) && (x < 0 || x + w > cw);
                    let out_y = !self.pans(parent, Axis::Y) && (y < 0 || y + h > ch);
                    if out_x || out_y {
                        let path = self.nodes[n].path.clone();
                        let num = |v: i64| Num::from_thousandths(v);
                        self.diags.push(
                            Diagnostic::warning(
                                code::LAYOUT_OVERFLOW,
                                format!(
                                    "'{}' extends outside the content box of {}: it spans x {} to {} and y {} to {}, but the content box is {} by {}.",
                                    self.name(n),
                                    self.quoted(parent),
                                    num(x),
                                    num(x + w),
                                    num(y),
                                    num(y + h),
                                    num(cw),
                                    num(ch)
                                ),
                            )
                            .with_hint("Enlarge the container, move the child, or set 'clip: true' on the container.")
                            .at(self.loaded.spans.location(&path, true)),
                        );
                    }
                }
            }
            // Text that does not fit.
            if self.nodes[n].text.is_some() || !self.nodes[n].zones.is_empty() {
                let pad = self.nodes[n].pad;
                let height = self.size(n, Axis::Y);
                let height = if self.shape_of(n).0 == Shape::Diamond {
                    height / 2
                } else if self.cap_axis(n) == Some(Axis::Y) {
                    height - 2 * self.cylinder_cap_of(n)
                } else {
                    height
                };
                let ch = (height - pad[0] - pad[2]).max(0);
                let fit_y = matches!(self.rule(n, Axis::Y), Rule::Fit { .. });
                let overflow = if self.nodes[n].zones.is_empty() {
                    self.text_layout(n)
                        .is_some_and(|l| l.overflow || (!fit_y && l.height.thousandths() > ch))
                } else {
                    self.zones_overflow(n, (!fit_y).then_some(ch))
                };
                if overflow {
                    let path = self.nodes[n].path.clone();
                    self.diags.push(
                        Diagnostic::warning(
                            code::LAYOUT_TEXT_OVERFLOW,
                            format!("The text of '{}' does not fit its box.", self.name(n)),
                        )
                        .with_hint(
                            "Widen or heighten the box, shorten the text, or lower the font size.",
                        )
                        .at(self.loaded.spans.location(&path, true)),
                    );
                }
            }
        }
    }

    /// The bounds of every element in diagram space, for the canvas rule.
    #[must_use]
    pub fn canvas_fixed(&self) -> Option<(i64, i64)> {
        self.canvas
    }

    /// The default canvas margin (`space.canvas`, else 16 units).
    #[must_use]
    pub fn canvas_margin(&self) -> i64 {
        match self.loaded.themes.tokens.get("space.canvas") {
            Some(Scalar::Number(n)) if n.thousandths() >= 0 => n.thousandths(),
            _ => CANVAS_MARGIN_DEFAULT,
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Family, _: Side) {}
