//! Sequence diagram layout (feature 011): a pure function of the text sizes, relative to (0, 0).
//! All lengths are thousandths of a unit.

use std::collections::BTreeMap;

use super::{Engine, rdiv};
use crate::geom::result::{
    IconGeometry, Point, Rect, SequenceBox, SequenceFragment, SequenceGeometry, SequenceMessage,
    SequenceParticipant, SequenceRule, SequenceTab, TextBox,
};
use crate::geom::text;
use crate::model::element::Element;
use crate::model::id::Id;
use crate::model::sequence::{
    Message, MessageKind, Note, NotePlace, ParticipantKind, Reference, Sequence, Step,
};
use crate::model::theme::{Scalar, Style};
use crate::value::Num;

/// The styles a sequence paints with; geometry refers to them by index.
#[derive(Clone, Debug, Default)]
pub(crate) struct SequencePaint {
    pub styles: Vec<Style>,
    /// The lifeline style of each participant.
    pub lifelines: Vec<usize>,
}

/// A laid-out sequence.
pub(super) struct Laid {
    geometry: SequenceGeometry,
    pub(super) size: [i64; 2],
    pub(super) paint: SequencePaint,
}

const U: i64 = 1000;
const HEAD_MIN: i64 = 100 * U;
const HEAD_GAP: i64 = 32 * U;
const ICON: i64 = 28 * U;
const FIGURE: i64 = 34 * U;
const BAR: i64 = 10 * U;
const LOOP: i64 = 32 * U;
const OUTSIDE: i64 = 56 * U;
const ROW: i64 = 16 * U;
const DEFAULT_WRAP: i64 = 200 * U;

fn num(v: i64) -> Num {
    Num::from_thousandths(v)
}

fn point(x: i64, y: i64) -> Point {
    Point {
        x: num(x),
        y: num(y),
    }
}

fn rect(x: i64, y: i64, w: i64, h: i64) -> Rect {
    Rect {
        x: num(x),
        y: num(y),
        w: num(w),
        h: num(h),
    }
}

/// Text measured but not yet placed.
#[derive(Clone)]
struct Label {
    layout: text::TextLayout,
    font: crate::geom::text::Font,
    substituted: bool,
    w: i64,
    h: i64,
}

impl Label {
    fn place(&self, x: i64, y: i64) -> TextBox {
        self.layout
            .clone()
            .into_box(point(x, y), self.font, self.substituted)
    }

    fn centered(&self, cx: i64, y: i64) -> TextBox {
        self.place(cx - self.w / 2, y)
    }
}

/// A styled part: its paint index, padding and wrap width.
#[derive(Clone, Copy)]
struct Part {
    paint: usize,
    pad: [i64; 4],
    wrap: i64,
}

/// A step with its text measured.
enum Item<'a> {
    Message(&'a Message, Option<Label>, Part),
    Fragment(Label, Vec<Option<Label>>, Vec<Vec<Item<'a>>>, Part),
    Note(&'a Note, Label, Part),
    Ref(&'a Reference, Label, Label, Part),
    Rule(Label, bool, Part),
}

struct Measure<'e, 'a, 'b> {
    engine: &'e mut Engine<'a>,
    chain: Vec<&'b Element>,
    path: String,
    paint: SequencePaint,
    cache: BTreeMap<(String, Vec<String>), Part>,
    number: usize,
}

impl Measure<'_, '_, '_> {
    fn part(&mut self, name: &str, class: &[String]) -> Part {
        let key = (name.to_string(), class.to_vec());
        if let Some(p) = self.cache.get(&key) {
            return *p;
        }
        let engine = &mut *self.engine;
        let style = engine
            .cascade
            .part(engine.loaded, &self.chain, name, class, None);
        let wrap = match style.0.get("max-width") {
            Some(Scalar::Number(n)) => n.thousandths(),
            _ => DEFAULT_WRAP,
        };
        let part = Part {
            paint: self.paint.styles.len(),
            pad: Engine::style_edges(&style, "padding"),
            wrap,
        };
        self.paint.styles.push(style);
        self.cache.insert(key, part);
        part
    }

    fn label(&mut self, part: Part, words: &str) -> Label {
        let style = self
            .paint
            .styles
            .get(part.paint)
            .cloned()
            .unwrap_or_default();
        let spec = self.engine.text_spec(&style, words, true, &self.path);
        let _ = self.engine.spend(words.chars().count() as u64);
        let layout = text::layout_breaking(
            &spec.text,
            spec.font,
            num(spec.size),
            num(spec.line_height),
            Some(num(part.wrap.max(U))),
            spec.align,
            "",
        );
        Label {
            w: layout.width.thousandths(),
            h: layout.height.thousandths(),
            font: spec.font,
            substituted: spec.substituted,
            layout,
        }
    }

    fn items<'s>(&mut self, steps: &'s [Step], autonumber: bool) -> Vec<Item<'s>> {
        let mut out = Vec::new();
        for step in steps {
            out.push(match step {
                Step::Message(m) => {
                    let part = self.part("message", &m.class);
                    self.number += 1;
                    let words = match (autonumber, m.text.is_empty()) {
                        (true, true) => format!("{}.", self.number),
                        (true, false) => format!("{}. {}", self.number, m.text),
                        (false, _) => m.text.clone(),
                    };
                    let label = (!words.is_empty()).then(|| self.label(part, &words));
                    Item::Message(m, label, part)
                }
                Step::Fragment(f) => {
                    let part = self.part("fragment", &f.class);
                    let bold = self.label(part, f.fragment.as_str());
                    let mut guards = Vec::new();
                    let mut branches = Vec::new();
                    let texts = std::iter::once((&f.text, &f.steps))
                        .chain(f.branches.iter().map(|b| (&b.text, &b.steps)));
                    for (words, inner) in texts {
                        guards.push(
                            (!words.is_empty()).then(|| self.label(part, &format!("[{words}]"))),
                        );
                        branches.push(self.items(inner, autonumber));
                    }
                    Item::Fragment(bold, guards, branches, part)
                }
                Step::Note(n) => {
                    let part = self.part("note", &n.class);
                    let label = self.label(part, &n.note);
                    Item::Note(n, label, part)
                }
                Step::Ref(r) => {
                    let part = self.part("fragment", &r.class);
                    let tab = self.label(part, "ref");
                    let label = self.label(part, &r.name);
                    Item::Ref(r, tab, label, part)
                }
                Step::Divider { divider } => {
                    let part = self.part("rule", &[]);
                    Item::Rule(self.label(part, divider), false, part)
                }
                Step::Delay { delay } => {
                    let part = self.part("rule", &[]);
                    Item::Rule(self.label(part, delay), true, part)
                }
            });
        }
        out
    }
}

/// A distance needed between the lifelines of two participants (indexes into the padded list).
type Need = (usize, usize, i64);

/// What the items need horizontally. Index 0 and `n + 1` stand for the outsides of the diagram.
fn needs(items: &[Item<'_>], at: &dyn Fn(&Id) -> usize, out: &mut Vec<Need>) {
    for item in items {
        match item {
            Item::Message(m, label, _) => {
                let w = label.as_ref().map_or(0, |l| l.w);
                match (&m.from, &m.to) {
                    (Some(a), Some(b)) if a == b => {
                        let i = at(a);
                        out.push((i, i + 1, LOOP + w + 24 * U));
                    }
                    (Some(a), Some(b)) => {
                        let (i, j) = (at(a), at(b));
                        out.push((i.min(j), i.max(j), w + 32 * U));
                    }
                    (None, Some(b)) => out.push((at(b) - 1, at(b), (w + 32 * U).max(OUTSIDE))),
                    (Some(a), None) => out.push((at(a), at(a) + 1, (w + 32 * U).max(OUTSIDE))),
                    (None, None) => {}
                }
            }
            Item::Fragment(_, _, branches, _) => {
                for b in branches {
                    needs(b, at, out);
                }
            }
            Item::Note(n, label, part) => {
                let w = label.w + part.pad[1] + part.pad[3];
                match &n.place {
                    NotePlace::RightOf(id) => out.push((at(id), at(id) + 1, w + 24 * U)),
                    NotePlace::LeftOf(id) => out.push((at(id) - 1, at(id), w + 24 * U)),
                    NotePlace::Over(ids) => {
                        if let [one] = ids.as_slice() {
                            let i = at(one);
                            out.push((i - 1, i, w / 2 + 12 * U));
                            out.push((i, i + 1, w / 2 + 12 * U));
                        }
                    }
                }
            }
            Item::Ref(..) | Item::Rule(..) => {}
        }
    }
}

/// The horizontal extent of what has been placed.
#[derive(Clone, Copy)]
struct Extent(i64, i64);

impl Extent {
    const EMPTY: Self = Self(i64::MAX, i64::MIN);

    fn add(&mut self, from: i64, to: i64) {
        self.0 = self.0.min(from.min(to));
        self.1 = self.1.max(from.max(to));
    }
}

struct Place<'a> {
    ids: Vec<&'a Id>,
    x: Vec<i64>,
    head: [i64; 2],
    y: i64,
    g: SequenceGeometry,
    /// Open activations of each participant: where each began and its place in `g.activations`.
    active: Vec<Vec<usize>>,
    activation: Part,
    rules: Vec<(usize, Label, Part)>,
}

impl Place<'_> {
    fn index(&self, id: &Id) -> usize {
        self.ids.iter().position(|i| *i == id).unwrap_or(0)
    }

    fn cx(&self, i: usize) -> i64 {
        self.x.get(i).copied().unwrap_or(0)
    }

    fn depth(&self, i: usize) -> i64 {
        i64::try_from(self.active.get(i).map_or(0, Vec::len)).unwrap_or(0)
    }

    /// Where a line leaving lifeline `i` toward `right` begins: the edge of its innermost bar.
    fn edge(&self, i: usize, right: bool) -> i64 {
        let n = self.depth(i);
        let x = self.cx(i);
        match (n, right) {
            (0, _) => x,
            (_, true) => x + n * BAR / 2,
            (_, false) => x + (n - 2) * BAR / 2,
        }
    }

    fn open(&mut self, i: usize, y: i64) {
        let left = self.cx(i) - BAR / 2 + self.depth(i) * BAR / 2;
        let index = self.g.activations.len();
        self.g.activations.push(SequenceBox {
            r#box: rect(left, y, BAR, 0),
            text: None,
            tab: None,
            paint: self.activation.paint,
        });
        if let Some(stack) = self.active.get_mut(i) {
            stack.push(index);
        }
    }

    fn close(&mut self, i: usize, y: i64) {
        let Some(index) = self.active.get_mut(i).and_then(Vec::pop) else {
            return;
        };
        if let Some(a) = self.g.activations.get_mut(index) {
            a.r#box.h = num((y - a.r#box.y.thousandths()).max(ROW / 2));
        }
    }

    fn run(&mut self, items: &[Item<'_>], extent: &mut Extent) {
        for item in items {
            match item {
                Item::Message(m, label, part) => self.message(m, label.as_ref(), *part, extent),
                Item::Fragment(tab, guards, branches, part) => {
                    self.fragment(tab, guards, branches, *part, extent);
                }
                Item::Note(n, label, part) => self.note(n, label, *part, extent),
                Item::Ref(r, tab, label, part) => self.reference(r, tab, label, *part, extent),
                Item::Rule(label, delay, part) => {
                    let h = label.h + part.pad[0] + part.pad[2];
                    let index = self.g.rules.len();
                    self.g.rules.push(SequenceRule {
                        r#box: rect(0, self.y, 0, h),
                        text: label.place(0, self.y + part.pad[0]),
                        delay: *delay,
                        paint: part.paint,
                    });
                    self.rules.push((index, label.clone(), *part));
                    extent.add(self.cx(0) - label.w / 2, self.cx(0) + label.w / 2);
                    self.y += h + ROW;
                }
            }
        }
    }

    fn message(&mut self, m: &Message, label: Option<&Label>, part: Part, extent: &mut Extent) {
        let from = m.from.as_ref().map(|id| self.index(id));
        let to = m.to.as_ref().map(|id| self.index(id));
        let (lw, lh) = label.map_or((0, 0), |l| (l.w, l.h));
        let own = from.is_some() && from == to;
        if m.create {
            // Room for the head above the arrow.
            self.y += (self.head[1] / 2 - lh).max(0);
        }
        let text;
        let mut destroy = None;
        let points;
        if let (true, Some(i)) = (own, from) {
            let top = self.y + 4 * U;
            let start = self.edge(i, true);
            if m.activate {
                self.open(i, top + LOOP / 2);
            }
            let end = self.edge(i, true);
            let bottom = top + lh.max(20 * U);
            let out = start.max(end) + LOOP;
            text = label.map(|l| l.place(out + 8 * U, top + (bottom - top - lh) / 2));
            extent.add(self.cx(i), out + 8 * U + lw);
            points = vec![
                point(start, top),
                point(out, top),
                point(out, bottom),
                point(end, bottom),
            ];
            if m.deactivate {
                self.close(i, bottom);
            }
            self.y = bottom + ROW;
        } else {
            let y = self.y + lh + 4 * U;
            let right = match (from, to) {
                (Some(a), Some(b)) => b > a,
                _ => true,
            };
            let start = from.map(|i| self.edge(i, right));
            if m.activate {
                if let Some(j) = to {
                    self.open(j, y);
                }
            }
            let mut end = to.map(|j| self.edge(j, !right));
            if m.create {
                if let Some(j) = to {
                    let half = self.head[0] / 2;
                    end = Some(if right {
                        self.cx(j) - half
                    } else {
                        self.cx(j) + half
                    });
                    if let Some(p) = self.g.participants.get_mut(j) {
                        let top = y - self.head[1] / 2;
                        move_head(p, top);
                    }
                }
            }
            let reach = (lw + 32 * U).max(OUTSIDE);
            let start = start.unwrap_or_else(|| end.unwrap_or(0) - reach);
            let end = end.unwrap_or(start + reach);
            text = label.map(|l| l.centered((start + end) / 2, self.y));
            let middle = (start + end) / 2;
            extent.add(start, end);
            extent.add(middle - lw / 2, middle + lw / 2);
            points = vec![point(start, y), point(end, y)];
            if m.deactivate {
                if let Some(i) = from {
                    self.close(i, y);
                }
            }
            if m.destroy {
                if let Some(j) = to {
                    destroy = Some(point(self.cx(j), y));
                    while self.depth(j) > 0 {
                        self.close(j, y);
                    }
                    if let Some(p) = self.g.participants.get_mut(j) {
                        p.lifeline[1] = point(self.x.get(j).copied().unwrap_or(0), y);
                    }
                }
            }
            self.y = y + ROW;
            if m.create {
                self.y += (self.head[1] / 2 - ROW).max(0) + 8 * U;
            }
        }
        let kind = MessageKind::ALL
            .iter()
            .find(|(_, k)| *k == m.kind)
            .map_or("sync", |(n, _)| n);
        self.g.messages.push(SequenceMessage {
            points,
            kind: kind.to_string(),
            text,
            destroy,
            found: from.is_none(),
            lost: to.is_none(),
            paint: part.paint,
        });
    }

    fn fragment(
        &mut self,
        tab: &Label,
        guards: &[Option<Label>],
        branches: &[Vec<Item<'_>>],
        part: Part,
        extent: &mut Extent,
    ) {
        let pad = part.pad;
        let tab_w = tab.w + pad[1] + pad[3];
        let tab_h = tab.h + pad[0] + pad[2];
        let top = self.y;
        // The frame is known only after its content, so its place is kept in the list.
        let index = self.g.fragments.len();
        self.g.fragments.push(SequenceFragment {
            r#box: rect(0, top, 0, 0),
            tab: SequenceTab {
                r#box: rect(0, top, tab_w, tab_h),
                text: tab.place(0, top + pad[0]),
            },
            guards: Vec::new(),
            separators: Vec::new(),
            paint: part.paint,
        });
        let mut inner = Extent::EMPTY;
        let mut tops = Vec::new();
        let mut heads = Vec::new();
        for (i, (guard, items)) in guards.iter().zip(branches).enumerate() {
            if i > 0 {
                tops.push(self.y);
            }
            let line = guard.as_ref().map_or(0, |l| l.h);
            if let Some(l) = guard {
                let at = if i == 0 { top + pad[0] } else { self.y + 4 * U };
                heads.push((i, l.clone(), at));
            }
            self.y += if i == 0 {
                tab_h.max(line)
            } else {
                line + 4 * U
            } + 8 * U;
            self.run(items, &mut inner);
        }
        if inner.0 > inner.1 {
            inner = Extent(self.cx(0), self.cx(self.x.len().saturating_sub(1)));
        }
        let head_w = heads
            .iter()
            .map(|(i, l, _)| l.w + if *i == 0 { tab_w } else { 0 } + 24 * U)
            .max()
            .unwrap_or(0)
            .max(tab_w);
        let left = inner.0 - 16 * U;
        let right = (inner.1 + 16 * U).max(left + head_w);
        let bottom = self.y;
        if let Some(f) = self.g.fragments.get_mut(index) {
            f.r#box = rect(left, top, right - left, bottom - top);
            f.tab.r#box.x = num(left);
            f.tab.text.at.x = num(left + pad[3]);
            f.guards = heads
                .iter()
                .map(|(i, l, at)| {
                    let x = left + 8 * U + if *i == 0 { tab_w } else { 0 };
                    l.place(x, *at)
                })
                .collect();
            f.separators = tops.into_iter().map(num).collect();
        }
        extent.add(left, right);
        self.y = bottom + ROW;
    }

    fn note(&mut self, n: &Note, label: &Label, part: Part, extent: &mut Extent) {
        let pad = part.pad;
        let mut w = label.w + pad[1] + pad[3];
        let h = label.h + pad[0] + pad[2];
        let left = match &n.place {
            NotePlace::RightOf(id) => {
                let i = self.index(id);
                self.edge(i, true) + 12 * U
            }
            NotePlace::LeftOf(id) => {
                let i = self.index(id);
                self.edge(i, false) - 12 * U - w
            }
            NotePlace::Over(ids) => {
                let xs: Vec<i64> = ids.iter().map(|id| self.cx(self.index(id))).collect();
                let low = xs.iter().copied().min().unwrap_or(0);
                let high = xs.iter().copied().max().unwrap_or(0);
                if high > low {
                    w = w.max(high - low + 40 * U);
                }
                (low + high) / 2 - w / 2
            }
        };
        self.g.notes.push(SequenceBox {
            r#box: rect(left, self.y, w, h),
            text: Some(label.centered(left + w / 2, self.y + pad[0])),
            tab: None,
            paint: part.paint,
        });
        extent.add(left, left + w);
        self.y += h + ROW;
    }

    fn reference(
        &mut self,
        r: &Reference,
        tab: &Label,
        label: &Label,
        part: Part,
        extent: &mut Extent,
    ) {
        let pad = part.pad;
        let tab_w = tab.w + pad[1] + pad[3];
        let tab_h = tab.h + pad[0] + pad[2];
        let xs: Vec<i64> = r.over.iter().map(|id| self.cx(self.index(id))).collect();
        let low = xs.iter().copied().min().unwrap_or(0);
        let high = xs.iter().copied().max().unwrap_or(0);
        let w = (high - low + 64 * U).max(label.w + 2 * tab_w + 16 * U);
        let h = tab_h + label.h + 8 * U;
        let left = (low + high) / 2 - w / 2;
        self.g.notes.push(SequenceBox {
            r#box: rect(left, self.y, w, h),
            text: Some(label.centered(left + w / 2, self.y + tab_h)),
            tab: Some(SequenceTab {
                r#box: rect(left, self.y, tab_w, tab_h),
                text: tab.place(left + pad[3], self.y + pad[0]),
            }),
            paint: part.paint,
        });
        extent.add(left, left + w);
        self.y += h + ROW;
    }
}

/// Moves a participant's head, and what is on it, so its top is at `top`.
fn move_head(p: &mut SequenceParticipant, top: i64) {
    let by = top - p.r#box.y.thousandths();
    let down = |n: &mut Num| *n = num(n.thousandths() + by);
    down(&mut p.r#box.y);
    down(&mut p.text.at.y);
    if let Some(i) = &mut p.icon {
        down(&mut i.r#box.y);
    }
    if let Some(f) = &mut p.figure {
        down(&mut f.y);
    }
    down(&mut p.lifeline[0].y);
}

/// Moves every point of the geometry by `(dx, dy)`.
fn translate(g: &mut SequenceGeometry, dx: i64, dy: i64) {
    let px = |n: &mut Num| *n = num(n.thousandths() + dx);
    let py = |n: &mut Num| *n = num(n.thousandths() + dy);
    let r = |r: &mut Rect| {
        px(&mut r.x);
        py(&mut r.y);
    };
    let p = |p: &mut Point| {
        px(&mut p.x);
        py(&mut p.y);
    };
    let t = |t: &mut TextBox| p(&mut t.at);
    for a in &mut g.participants {
        r(&mut a.r#box);
        t(&mut a.text);
        if let Some(i) = &mut a.icon {
            r(&mut i.r#box);
        }
        if let Some(f) = &mut a.figure {
            r(f);
        }
        a.lifeline.iter_mut().for_each(p);
    }
    for b in g
        .groups
        .iter_mut()
        .chain(&mut g.activations)
        .chain(&mut g.notes)
    {
        r(&mut b.r#box);
        if let Some(x) = &mut b.text {
            t(x);
        }
        if let Some(tab) = &mut b.tab {
            r(&mut tab.r#box);
            t(&mut tab.text);
        }
    }
    for f in &mut g.fragments {
        r(&mut f.r#box);
        r(&mut f.tab.r#box);
        t(&mut f.tab.text);
        f.guards.iter_mut().for_each(t);
        f.separators.iter_mut().for_each(py);
    }
    for m in &mut g.messages {
        m.points.iter_mut().for_each(p);
        if let Some(x) = &mut m.text {
            t(x);
        }
        if let Some(d) = &mut m.destroy {
            p(d);
        }
    }
    for rule in &mut g.rules {
        r(&mut rule.r#box);
        t(&mut rule.text);
    }
}

impl Laid {
    /// The geometry with its top-left corner at `origin`.
    pub(super) fn at(&self, origin: [i64; 2]) -> SequenceGeometry {
        let mut g = self.geometry.clone();
        translate(&mut g, origin[0], origin[1]);
        g
    }
}

impl Engine<'_> {
    pub(super) fn sequence_layout(
        &mut self,
        el: &Element,
        seq: &Sequence,
        chain: &[&Element],
        path: &str,
    ) -> Laid {
        let mut chain: Vec<&Element> = chain.to_vec();
        chain.push(el);
        let mut m = Measure {
            engine: self,
            chain,
            path: path.to_string(),
            paint: SequencePaint::default(),
            cache: BTreeMap::new(),
            number: 0,
        };

        // Heads: all one size.
        let mut heads = Vec::new();
        let mut size = [HEAD_MIN, 0];
        for p in seq.participants.values() {
            let part = m.part("participant", &p.class);
            let label = m.label(part, &p.text);
            let art = if p.icon.is_some() {
                ICON + 4 * U
            } else if p.kind == ParticipantKind::Actor {
                FIGURE + 4 * U
            } else {
                0
            };
            let cap = match p.kind {
                ParticipantKind::Database => 12 * U,
                _ => 0,
            };
            let w = label.w + part.pad[1] + part.pad[3];
            let h = art + cap + label.h + part.pad[0] + part.pad[2];
            size = [size[0].max(w), size[1].max(h)];
            let lifeline = m.part("lifeline", &p.class);
            m.paint.lifelines.push(lifeline.paint);
            heads.push((label, part, art, cap));
        }
        let activation = m.part("activation", &[]);
        let group = m.part("group", &[]);
        let titles: Vec<Label> = seq
            .groups
            .values()
            .map(|g| m.label(group, &g.text))
            .collect();
        let items = m.items(&seq.steps, seq.autonumber);
        let paint = m.paint;

        let ids: Vec<&Id> = seq.participants.keys().collect();
        let n = ids.len();
        // Lifelines are spaced so that everything between two of them fits.
        let at = |id: &Id| ids.iter().position(|i| *i == id).map_or(1, |i| i + 1);
        let mut wanted = Vec::new();
        needs(&items, &at, &mut wanted);
        wanted.sort_by_key(|(i, j, _)| (j - i, *i));
        let mut gaps = vec![size[0] + HEAD_GAP; n + 1];
        if let Some(first) = gaps.first_mut() {
            *first = 0;
        }
        if let Some(last) = gaps.last_mut() {
            *last = 0;
        }
        for (i, j, need) in wanted {
            // The outer gaps are free: the diagram grows to hold what sticks out.
            let (lo, hi) = (i.max(1), j.min(n));
            if i == 0 || j > n || lo >= hi {
                continue;
            }
            let Some(span) = gaps.get_mut(lo..hi) else {
                continue;
            };
            let have: i64 = span.iter().sum();
            let count = i64::try_from(span.len()).unwrap_or(1).max(1);
            if need > have {
                let extra = rdiv(i128::from(need - have), i128::from(count)) + 1;
                for g in span {
                    *g += extra;
                }
            }
        }
        let mut x = Vec::with_capacity(n);
        let mut cursor = size[0] / 2;
        for i in 0..n {
            x.push(cursor);
            cursor += gaps.get(i + 1).copied().unwrap_or(0);
        }

        let title_h = titles
            .iter()
            .map(|t| t.h + group.pad[0] + group.pad[2])
            .max()
            .unwrap_or(0);
        let mut place = Place {
            x,
            head: size,
            y: title_h + size[1] + ROW,
            g: SequenceGeometry::default(),
            active: vec![Vec::new(); n],
            activation,
            rules: Vec::new(),
            ids,
        };
        for (i, ((id, p), (label, part, art, cap))) in
            seq.participants.iter().zip(&heads).enumerate()
        {
            let cx = place.cx(i);
            let top = title_h;
            let inner = top + (size[1] - art - cap - label.h) / 2 + cap;
            let kind = ParticipantKind::ALL
                .iter()
                .find(|(_, k)| *k == p.kind)
                .map_or("service", |(n, _)| n);
            place.g.participants.push(SequenceParticipant {
                id: id.to_string(),
                kind: kind.to_string(),
                r#box: rect(cx - size[0] / 2, top, size[0], size[1]),
                text: label.centered(cx, inner + art),
                icon: p.icon.as_ref().map(|name| IconGeometry {
                    name: name.clone(),
                    r#box: rect(cx - ICON / 2, inner, ICON, ICON),
                }),
                figure: (p.icon.is_none() && p.kind == ParticipantKind::Actor)
                    .then(|| rect(cx - FIGURE / 2, inner, FIGURE, FIGURE)),
                lifeline: [point(cx, top + size[1]), point(cx, 0)],
                paint: part.paint,
            });
        }
        let mut extent = Extent::EMPTY;
        if n > 0 {
            extent.add(place.cx(0) - size[0] / 2, place.cx(n - 1) + size[0] / 2);
        }
        // Lifelines end below the last step, unless destroyed first; 0 marks "not yet".
        place.run(&items, &mut extent);
        let bottom = place.y + 8 * U;
        for i in 0..n {
            while place.depth(i) > 0 {
                place.close(i, place.y);
            }
        }
        for p in &mut place.g.participants {
            if p.lifeline[1].y.thousandths() == 0 {
                p.lifeline[1].y = num(bottom);
            }
        }
        for ((_, g), title) in seq.groups.iter().zip(&titles) {
            let xs: Vec<i64> = g
                .participants
                .iter()
                .map(|id| place.cx(place.index(id)))
                .collect();
            let (Some(low), Some(high)) = (xs.iter().min(), xs.iter().max()) else {
                continue;
            };
            let width = (high - low + size[0] + 16 * U).max(title.w + 16 * U);
            let left = (low + high) / 2 - width / 2;
            place.g.groups.push(SequenceBox {
                r#box: rect(left, 0, width, bottom),
                text: Some(title.centered(left + width / 2, group.pad[0])),
                tab: None,
                paint: group.paint,
            });
            extent.add(left, left + width);
        }
        // Dividers and delays span the whole width, now that it is known.
        for (index, label, part) in &place.rules {
            let width = (extent.1 - extent.0).max(label.w + part.pad[1] + part.pad[3]);
            if let Some(rule) = place.g.rules.get_mut(*index) {
                rule.r#box.x = num(extent.0);
                rule.r#box.w = num(width);
                rule.text.at.x = num(extent.0 + (width - label.w) / 2);
            }
        }
        if extent.0 > extent.1 {
            extent = Extent(0, 0);
        }
        let mut geometry = place.g;
        translate(&mut geometry, -extent.0, 0);
        Laid {
            geometry,
            size: [extent.1 - extent.0, bottom],
            paint,
        }
    }
}
