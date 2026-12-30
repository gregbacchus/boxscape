//! Connector resolution: attachments, end spacing, routes and the owning container's space
//! (contracts/anchors-and-spacing.md A3 to A5, contracts/routes-and-jumps.md R1 to R5).

// INVARIANT: ends come in pairs (`[End; 2]`) and `k` is 0 or 1, so those indexings cannot panic.
#![allow(clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, code};
use crate::geom::anchors;
use crate::geom::num::ROUTE_STUB_DEFAULT;
use crate::geom::result::{
    Attachment as Att, ConnectorGeometry, Corner, Curve, Hop, LabelBox, MarkerFill, MarkerOutline,
    MarkerPart, Markers, Point, Rect, Segment,
};
use crate::geom::route;
use crate::geom::spacing::{self, EndRole, SpacedEnd};
use crate::geom::{corners, jumps, labels, markers, text};
use crate::model::attachment::{Anchor, Attachment, Target};
use crate::model::connector::{Cardinality, Connector, Ends, Marker, Notation, RouteStyle, Side};
use crate::model::element::Shape;
use crate::model::id::Id;
use crate::model::theme::Scalar;
use crate::model::theme::Style;

use crate::value::{Amount, End as End_, Num, Value};

use super::{Axis, Engine, pct, rdiv};

/// How an end is placed on its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Placement {
    /// On a side, at the authored fraction or (when `None`) at a spaced one.
    Side(Option<i64>),
    /// A fixed anchor point; the direction comes from the other end.
    Fixed,
}

/// One end of a connector while it is being resolved.
struct End {
    node: usize,
    slot: Option<String>,
    rect: [i64; 4],
    shape: Shape,
    radius: i64,
    center: [i64; 2],
    place: Placement,
    anchor: Option<Anchor>,
    /// An anchor the element's art declares, which fixes the end.
    custom: Option<[i64; 2]>,
    side: Side,
    fraction: i64,
    point: [i64; 2],
}

/// The notation that draws `c`'s cardinality: its own, else the `cardinality.notation` style.
fn notation(c: &Connector, style: &Style) -> Notation {
    c.cardinality
        .as_ref()
        .and_then(|k| k.notation)
        .unwrap_or_else(|| match style.0.get("cardinality.notation") {
            Some(Scalar::Text(t)) if t == "uml" => Notation::Uml,
            _ => Notation::Crowfoot,
        })
}

/// The end markers to draw: the authored ones plus crow's-foot cardinality.
fn effective_ends(c: &Connector, style: &Style) -> Option<Ends> {
    let mut ends = c.ends.clone().unwrap_or_default();
    if let Some(k) = &c.cardinality {
        if notation(c, style) == Notation::Crowfoot {
            ends.from = k.from.map(Cardinality::marker).or(ends.from);
            ends.to = k.to.map(Cardinality::marker).or(ends.to);
        }
    }
    (ends != Ends::default()).then_some(ends)
}

/// The UML multiplicity text at each end.
fn multiplicity(c: &Connector, style: &Style) -> [Option<&'static str>; 2] {
    match &c.cardinality {
        Some(k) if notation(c, style) == Notation::Uml => {
            [k.from.map(Cardinality::uml), k.to.map(Cardinality::uml)]
        }
        _ => [None, None],
    }
}

/// A box of `size` just outside the element side an end sits on, clear of the line.
fn beside(point: [i64; 2], side: Side, extent: [i64; 2]) -> [i64; 4] {
    const GAP: i64 = 3_000;
    let [x, y] = point;
    let [w, h] = extent;
    let (left, top) = match side {
        Side::Right | Side::Top => (x + GAP, y - h - GAP),
        Side::Left => (x - w - GAP, y - h - GAP),
        Side::Bottom => (x + GAP, y + GAP),
    };
    [left, top, w, h]
}

/// Ends grouped by target node, slot and side: `(connector index, end index)` members.
type Groups = BTreeMap<(usize, Option<String>, usize), Vec<(usize, usize)>>;

const fn side_index(s: Side) -> usize {
    match s {
        Side::Top => 0,
        Side::Right => 1,
        Side::Bottom => 2,
        Side::Left => 3,
    }
}

fn pt(p: [i64; 2]) -> Point {
    Point {
        x: Num::from_thousandths(p[0]),
        y: Num::from_thousandths(p[1]),
    }
}

impl Engine<'_> {
    /// The nearest common proper ancestor of two nodes (0 for the diagram root).
    fn common_ancestor(&self, a: usize, b: usize) -> usize {
        let chain = |mut n: usize| {
            let mut v = Vec::new();
            while n != 0 {
                n = self.parent_of(n);
                v.push(n);
            }
            v
        };
        let ca = chain(a);
        chain(b).into_iter().find(|n| ca.contains(n)).unwrap_or(0)
    }

    /// The box of an element, or of one of its slots, in diagram space.
    fn target_rect(&mut self, node: usize, slot: Option<&str>) -> [i64; 4] {
        let (ax, ay) = (self.abs(node, Axis::X), self.abs(node, Axis::Y));
        let (w, h) = (self.size(node, Axis::X), self.size(node, Axis::Y));
        if let Some(name) = slot {
            if let Some(r) = self.part_rect(node, name) {
                return r;
            }
            for (i, band) in self.bands(node) {
                if self
                    .nodes
                    .get(node)
                    .and_then(|n| n.slots.get(i))
                    .map(|s| s.name.as_str())
                    == Some(name)
                {
                    return [ax + band[0], ay + band[1], band[2], band[3]];
                }
            }
        }
        [ax, ay, w, h]
    }

    /// The rectangle of a table part addressed as `rows.<row>` or `cells.<row>.<column>`.
    fn part_rect(&mut self, node: usize, name: &str) -> Option<[i64; 4]> {
        let mut parts = name.split('.');
        let kind = parts.next()?;
        let table = self.table_geometry(node)?;
        let row = table.rows.get(parts.next()?)?;
        let r = match kind {
            "rows" => row.r#box,
            "cells" => row.cells.get(parts.next()?)?.r#box,
            _ => return None,
        };
        Some([r.x, r.y, r.w, r.h].map(Num::thousandths))
    }

    fn build_end(&mut self, att: &Attachment) -> Option<End> {
        let node = *self.node_ids.get(&att.id)?;
        let slot = match &att.target {
            Target::Element => None,
            Target::Slot(s) => Some(s.clone()),
            Target::Row(r) => Some(format!("rows.{r}")),
            Target::Cell(r, c) => Some(format!("cells.{r}.{c}")),
        };
        let mut rect = self.target_rect(node, slot.as_deref());
        // Connectors meet the icon itself, not the box it shares with its caption (feature 010).
        if slot.is_none() {
            if let Some(square) = self.icon_square(node) {
                rect = square;
            }
        }
        let (shape, radius) = if slot.is_some() {
            (Shape::Rectangle, 0)
        } else {
            self.shape_of(node)
        };
        let (ax, ay) = (self.abs(node, Axis::X), self.abs(node, Axis::Y));
        let (w, h) = (self.size(node, Axis::X), self.size(node, Axis::Y));
        let part = matches!(att.target, Target::Row(_) | Target::Cell(..));
        let center = if part || rect != self.target_rect(node, slot.as_deref()) {
            [
                rect[0] + rdiv(i128::from(rect[2]), 2),
                rect[1] + rdiv(i128::from(rect[3]), 2),
            ]
        } else {
            [ax + rdiv(i128::from(w), 2), ay + rdiv(i128::from(h), 2)]
        };
        let custom = slot.as_deref().and_then(|name| {
            let r = self.target_rect(node, None);
            let found = self
                .art_anchors(node, r)
                .into_iter()
                .find(|(a, _)| a == name);
            found.map(|(_, p)| p)
        });
        let (place, side) = match att.anchor {
            None if custom.is_some() => (Placement::Fixed, Side::Right),
            None => (Placement::Side(None), Side::Right),
            Some(a) if a.is_side() => {
                let side = match a {
                    Anchor::Top => Side::Top,
                    Anchor::Right => Side::Right,
                    Anchor::Bottom => Side::Bottom,
                    _ => Side::Left,
                };
                (Placement::Side(att.fraction.map(Num::thousandths)), side)
            }
            Some(_) => (Placement::Fixed, Side::Right),
        };
        Some(End {
            node,
            slot,
            rect,
            shape,
            radius,
            center,
            place,
            anchor: att.anchor,
            custom,
            side,
            fraction: 0,
            point: center,
        })
    }

    /// One unwrapped line of connector text in the connector's style.
    fn label_layout(&mut self, style: &Style, text_s: &str, what: &str) -> text::TextLayout {
        let spec = self.text_spec(style, text_s, false, what);
        text::layout(
            &spec.text,
            spec.font,
            Num::from_thousandths(spec.size),
            Num::from_thousandths(spec.line_height),
            None,
            spec.align,
        )
    }

    /// The room two consecutive in-flow siblings `a` then `b` need between them on `main` for the
    /// labels of the connectors that join their facing sides (contracts/connector-gap.md): the largest
    /// label extent along the flow, plus both end markers, plus the marker size as clearance on each
    /// side. 0 when no such connector has a label. Depends on text and style only, never on positions.
    pub(super) fn connector_gap(&mut self, a: usize, b: usize, main: Axis) -> i64 {
        let loaded = self.loaded;
        let Some(diagram) = &loaded.diagram else {
            return 0;
        };
        let (Some(ida), Some(idb)) = (
            self.nodes.get(a).and_then(|n| n.id),
            self.nodes.get(b).and_then(|n| n.id),
        ) else {
            return 0;
        };
        let (before, after) = if main == Axis::X {
            (Anchor::Left, Anchor::Right)
        } else {
            (Anchor::Top, Anchor::Bottom)
        };
        let faces = |att: &Attachment, id: &Id, side: Anchor| {
            att.id == *id
                && matches!(att.target, Target::Element | Target::Row(_))
                && att.anchor.is_none_or(|x| x == side || x == Anchor::Center)
        };
        let mut need = 0;
        let key = (a.min(b), a.max(b));
        let Some(links) = self.labeled_pairs.get(&key).cloned() else {
            return 0;
        };
        for id in links {
            let Some(c) = diagram.connectors.get(id) else {
                continue;
            };
            if self.spend(1) {
                break;
            }

            let (Ok(f), Ok(t)) = (Attachment::from_ref(&c.from), Attachment::from_ref(&c.to))
            else {
                continue;
            };
            let forward = faces(&f, ida, after) && faces(&t, idb, before);
            let backward = faces(&f, idb, before) && faces(&t, ida, after);
            if !forward && !backward {
                continue;
            }
            let style = self.connector_styles.get(id).cloned().unwrap_or_default();
            let marker_size = match style.0.get("marker.size") {
                Some(Scalar::Number(n)) => n.thousandths(),
                _ => 8000,
            };
            let mut extent = 0;
            let mut widest = 0;
            for text_s in multiplicity(c, &style).into_iter().flatten() {
                let l = self.label_layout(&style, text_s, "cardinality");
                let e = if main == Axis::X { l.width } else { l.height };
                extent += e.thousandths() + marker_size;
                widest = widest.max(e.thousandths());
            }
            for (k, label) in c.labels.iter().enumerate() {
                let spec = self.text_spec(
                    &style,
                    &label.text,
                    false,
                    &format!("connectors.{id}.labels.{k}"),
                );
                let l = text::layout(
                    &spec.text,
                    spec.font,
                    Num::from_thousandths(spec.size),
                    Num::from_thousandths(spec.line_height),
                    None,
                    spec.align,
                );
                let e = if main == Axis::X { l.width } else { l.height };
                extent = extent.max(e.thousandths());
            }
            let effective = effective_ends(c, &style);
            let ends = effective.as_ref();
            let markers_len: i64 = ends.map_or(0, |e| {
                [e.from, e.to]
                    .into_iter()
                    .flatten()
                    .map(|m| markers::extent(m, marker_size))
                    .sum()
            });
            // A bent route splits the gap in two, so each half must hold the longer marker.
            let longest: i64 = ends.map_or(0, |e| {
                [e.from, e.to]
                    .into_iter()
                    .flatten()
                    .map(|m| markers::extent(m, marker_size))
                    .max()
                    .unwrap_or(0)
            });
            let halves = if c.cardinality.is_some() {
                2 * longest.max(widest) + 2 * marker_size
            } else {
                0
            };
            need = need.max(extent + markers_len + 2 * marker_size).max(halves);
        }
        need
    }

    fn stub_of(&self, id: &Id) -> i64 {
        match self
            .connector_styles
            .get(id)
            .and_then(|style| style.0.get("route.stub"))
        {
            Some(Scalar::Number(n)) => n.thousandths(),
            _ => ROUTE_STUB_DEFAULT,
        }
    }

    /// Resolves every connector (in id order).
    pub fn connectors(&mut self) -> BTreeMap<String, ConnectorGeometry> {
        let loaded = self.loaded;
        let Some(diagram) = &loaded.diagram else {
            return BTreeMap::new();
        };
        let list: Vec<(&Id, &Connector)> = diagram.connectors.iter().collect();
        if list.is_empty() {
            return BTreeMap::new();
        }

        // 1. Build both ends of every connector.
        let mut ends: Vec<Option<[End; 2]>> = Vec::with_capacity(list.len());
        for (_, c) in &list {
            let pair = Attachment::from_ref(&c.from)
                .ok()
                .zip(Attachment::from_ref(&c.to).ok())
                .and_then(|(f, t)| self.build_end(&f).zip(self.build_end(&t)))
                .map(|(f, t)| [f, t]);
            ends.push(pair);
        }

        // 2. Sides of unnamed ends (forced by the route, else the dominant axis).
        for (i, (_, c)) in list.iter().enumerate() {
            let Some(pair) = ends.get_mut(i).and_then(Option::as_mut) else {
                continue;
            };
            let centers = [pair[0].center, pair[1].center];
            for (k, forced) in [
                c.route.as_ref().and_then(|r| r.exit),
                c.route.as_ref().and_then(|r| r.enter),
            ]
            .into_iter()
            .enumerate()
            {
                let (this, other) = (centers[k], centers[1 - k]);
                if let Some(e) = pair.get_mut(k) {
                    if e.place == Placement::Side(None) && e.anchor.is_none() {
                        let row = e.slot.as_deref().is_some_and(|s| s.starts_with("rows."));
                        e.side = forced.unwrap_or_else(|| {
                            if row {
                                // A row is met from its left or right, whichever faces the other end.
                                if other[0] < this[0] {
                                    Side::Left
                                } else {
                                    Side::Right
                                }
                            } else {
                                spacing::default_side(other[0] - this[0], other[1] - this[1])
                            }
                        });
                    }
                }
            }
        }

        // 3. Fixed anchor points (they never move).
        for pair in ends.iter_mut().flatten() {
            for e in pair.iter_mut() {
                if let Some(point) = e.custom {
                    e.point = point;
                    continue;
                }
                if e.place == Placement::Fixed {
                    // The far cap's center is inside the plain body, so a line there ends where the cap
                    // meets the outline instead (contracts/cylinders.md C4). The visible end face keeps
                    // its cap center.
                    let cap_side = e.anchor.and_then(|a| match a {
                        Anchor::Bottomcenter => Some(Side::Bottom),
                        Anchor::Rightcenter => Some(Side::Right),
                        _ => None,
                    });
                    if let Some(side) = cap_side {
                        e.point = anchors::side_point(e.shape, e.rect, e.radius, side, 500);
                        continue;
                    }
                    let name = e.anchor.map_or("center", |a| match a {
                        Anchor::Ellipse => "right",
                        a => a.as_str(),
                    });
                    e.point = anchors::anchor(e.shape, e.rect, e.radius, name).unwrap_or(e.center);
                }
            }
        }

        // 4. Directions of fixed ends: the dominant axis toward the other end's point.
        // Side-placed ends need their points first, so place those, then come back.
        let mut groups: Groups = BTreeMap::new();
        for (i, pair) in ends.iter().enumerate() {
            let Some(pair) = pair else { continue };
            for (k, e) in pair.iter().enumerate() {
                if matches!(e.place, Placement::Side(_)) {
                    groups
                        .entry((e.node, e.slot.clone(), side_index(e.side)))
                        .or_default()
                        .push((i, k));
                }
            }
        }
        for members in groups.values() {
            let mut explicit: Vec<i64> = Vec::new();
            let mut spaced: Vec<(usize, usize)> = Vec::new();
            for &(i, k) in members {
                match ends.get(i).and_then(|p| p.as_ref()).map(|p| &p[k]) {
                    Some(End {
                        place: Placement::Side(Some(f)),
                        ..
                    }) => explicit.push(*f),
                    Some(_) => spaced.push((i, k)),
                    None => {}
                }
            }
            let keys: Vec<SpacedEnd<'_>> = spaced
                .iter()
                .filter_map(|&(i, k)| {
                    let pair = ends.get(i)?.as_ref()?;
                    let (this, other) = (pair.get(k)?, pair.get(1 - k)?);
                    let along = if matches!(this.side, Side::Top | Side::Bottom) {
                        other.center[0]
                    } else {
                        other.center[1]
                    };
                    Some(SpacedEnd {
                        along,
                        connector: list.get(i)?.0.as_str(),
                        role: if k == 0 { EndRole::Start } else { EndRole::End },
                    })
                })
                .collect();
            let fractions = spacing::assign(&explicit, &keys);
            for (&(i, k), f) in spaced.iter().zip(fractions) {
                if let Some(e) = ends
                    .get_mut(i)
                    .and_then(Option::as_mut)
                    .and_then(|p| p.get_mut(k))
                {
                    e.fraction = f;
                }
            }
        }
        for pair in ends.iter_mut().flatten() {
            for e in pair.iter_mut() {
                if let Placement::Side(explicit) = e.place {
                    if let Some(f) = explicit {
                        e.fraction = f;
                    }
                    let v = anchors::side_point(e.shape, e.rect, e.radius, e.side, e.fraction);
                    e.point = v;
                }
            }
        }
        for pair in ends.iter_mut().flatten() {
            let points = [pair[0].point, pair[1].point];
            for (k, e) in pair.iter_mut().enumerate() {
                if e.place == Placement::Fixed {
                    let (this, other) = (points[k], points[1 - k]);
                    e.side = spacing::default_side(other[0] - this[0], other[1] - this[1]);
                    e.fraction = along_fraction(e.rect, e.side, this);
                }
            }
        }

        // An end below a captioned icon leaves from under the caption, not through it.
        for e in ends.iter_mut().flatten().flatten() {
            if e.slot.is_none() && e.side == Side::Bottom && self.icon_square(e.node).is_some() {
                let outer = self.target_rect(e.node, None);
                e.point[1] += outer[1] + outer[3] - (e.rect[1] + e.rect[3]);
            }
        }

        self.coincident_ends(&list, &ends);
        if self.aborted() {
            return BTreeMap::new();
        }

        // 4b. An end that lands under a badge stops at the badge's outline (feature 006, FR-015).
        for pair in ends.iter_mut().flatten() {
            for e in pair.iter_mut() {
                if e.slot.is_none() {
                    if let Some(p) = self.badge_end(e.node, e.side, e.point) {
                        e.point = p;
                    }
                }
            }
        }

        // 5. Routes, in the owning container's space.
        let mut out = BTreeMap::new();
        let mut bounds: Option<[i64; 4]> = None;
        let mut lines: Vec<(usize, Vec<[i64; 2]>)> = Vec::new();
        let mut jump_inputs: Vec<jumps::Input<'_>> = Vec::new();
        let mut jump_owner: Vec<(String, [i64; 2])> = Vec::new();
        let mut round_inputs: Vec<(i64, i64, i64)> = Vec::new();
        let mut all_labels: Vec<[i64; 4]> = Vec::new();
        // A connector may cross a container (a swim lane); only other elements are obstacles
        // (contracts/swim-lanes.md S3).
        let named: Vec<usize> = (1..self.nodes.len())
            .filter(|n| {
                self.nodes
                    .get(*n)
                    .is_some_and(|nd| nd.id.is_some() && nd.kind.is_none())
            })
            .collect();
        let mut obstacles: Vec<Obstacle> = named
            .into_iter()
            .map(|n| (n, self.target_rect(n, None), None))
            .collect();
        // A badge is an obstacle of its own element, so its element's connectors are exempt.
        for (n, list) in &self.badges {
            for b in list {
                obstacles.push((*n, b.rect, Some(b.pos.as_str())));
            }
        }
        let index = ObstacleIndex::new(&obstacles);
        let mut candidates = Vec::new();
        for (i, (id, c)) in list.iter().enumerate() {
            if self.spend(1) {
                break;
            }
            let Some(pair) = ends.get(i).and_then(Option::as_ref) else {
                continue;
            };
            let (s, e) = (&pair[0], &pair[1]);
            let stub = self.stub_of(id);
            let style = c.route.as_ref().map_or(RouteStyle::Elbow, |r| r.style);
            let owner = self.common_ancestor(s.node, e.node);
            let origin = if owner == 0 {
                [0, 0]
            } else {
                [
                    self.abs(owner, Axis::X)
                        + self.content_offset(owner, Axis::X)
                        + self.pan(owner, Axis::X),
                    self.abs(owner, Axis::Y)
                        + self.content_offset(owner, Axis::Y)
                        + self.pan(owner, Axis::Y),
                ]
            };
            let (poly, curve) = match style {
                RouteStyle::Straight => (vec![s.point, e.point], None),
                RouteStyle::Curve => (
                    Vec::new(),
                    Some(route::curve(s.point, s.side, e.point, e.side)),
                ),
                RouteStyle::Elbow => {
                    let via: Vec<[i64; 2]> = c.route.as_ref().map_or_else(Vec::new, |r| {
                        r.via
                            .iter()
                            .map(|[x, y]| {
                                [
                                    self.owner_coord(x, Axis::X, owner, origin, s, e),
                                    self.owner_coord(y, Axis::Y, owner, origin, s, e),
                                ]
                            })
                            .collect()
                    });
                    let mut p = if via.is_empty() {
                        route::elbow(s.point, s.side, e.point, e.side, stub)
                    } else {
                        route::through(s.point, s.side, &via, e.point)
                    };
                    if let Some(r) = &c.route {
                        for (idx, v) in &r.segments {
                            let k = usize::try_from(*idx).unwrap_or(usize::MAX);
                            // Pins move interior segments; the first and last stay on their
                            // attachments.
                            if k == 0 || k + 2 >= p.len() {
                                continue;
                            }
                            let (Some(a), Some(b)) = (p.get(k).copied(), p.get(k + 1).copied())
                            else {
                                continue;
                            };
                            let axis = if a[1] == b[1] {
                                Axis::Y
                            } else if a[0] == b[0] {
                                Axis::X
                            } else {
                                continue;
                            };
                            let at = self.owner_coord(v, axis, owner, origin, s, e);
                            for q in [k, k + 1] {
                                if let Some(pt) = p.get_mut(q) {
                                    pt[axis.i()] = at;
                                }
                            }
                        }
                        p = route::simplify(&p);
                    }
                    (p, None)
                }
            };
            if !poly.is_empty() {
                let skip = self.ancestors_and_self(&[s.node, e.node]);
                let hits = index.candidates(&poly);
                if self.spend(hits.len() as u64) {
                    return out;
                }
                candidates.clear();
                candidates.extend_from_slice(hits);
                candidates.sort_unstable(); // Restore document order for diagnostics.
                for &idx in &candidates {
                    let (n, r, badge) = &obstacles[idx];
                    if skip.contains(n) {
                        continue;
                    }
                    if self.spend(poly.len().saturating_sub(1) as u64) {
                        return out;
                    }
                    if poly.windows(2).any(|w| match w {
                        [a, b] => crosses(*a, *b, *r),
                        _ => false,
                    }) {
                        if self.spend(WARNING_WORK) {
                            return out;
                        }
                        let name = self.name(*n);
                        let what = badge.map_or_else(
                            || format!("element '{name}'"),
                            |p| format!("the {p} badge of element '{name}'"),
                        );
                        let d = Diagnostic::warning(
                            code::ROUTE_CROSSES_ELEMENT,
                            format!("Connector '{id}' crosses {what}."),
                        )
                        .with_hint(
                            "Add a waypoint under 'route.via' or pin a segment under 'route.segments' to steer around it.",
                        )
                        .at(self.loc(&format!("connectors.{id}"), "route"));
                        self.diags.push(d);
                    }
                }
                lines.push((i, poly.clone()));
            }
            let local = |p: [i64; 2]| [p[0] - origin[0], p[1] - origin[1]];
            let mut grow = |p: [i64; 2]| {
                bounds = Some(bounds.map_or([p[0], p[1], p[0], p[1]], |b| {
                    [
                        b[0].min(p[0]),
                        b[1].min(p[1]),
                        b[2].max(p[0]),
                        b[3].max(p[1]),
                    ]
                }));
            };
            let mut path: Vec<Segment> = Vec::new();
            for w in poly.windows(2) {
                if let [a, b] = w {
                    path.push(Segment {
                        from: pt(local(*a)),
                        to: pt(local(*b)),
                    });
                }
                for p in w {
                    grow(*p);
                }
            }
            if let (true, Some(p)) = (path.is_empty() && curve.is_none(), poly.first()) {
                path.push(Segment {
                    from: pt(local(*p)),
                    to: pt(local(*p)),
                });
                grow(*p);
            }
            let curve = curve.map(|k| {
                for p in k {
                    grow(p);
                }
                Curve {
                    p0: pt(local(k[0])),
                    p1: pt(local(k[1])),
                    p2: pt(local(k[2])),
                    p3: pt(local(k[3])),
                }
            });
            let mut label_boxes = Vec::new();
            let cstyle = self.connector_styles.get(id).cloned().unwrap_or_default();
            for (k, text_s) in multiplicity(c, &cstyle).into_iter().enumerate() {
                let Some(text_s) = text_s else { continue };
                let end = if k == 0 { s } else { e };
                let l = self.label_layout(&cstyle, text_s, "cardinality");
                let size = [l.width.thousandths(), l.height.thousandths()];
                let b = beside(end.point, end.side, size);
                grow([b[0], b[1]]);
                grow([b[0] + b[2], b[1] + b[3]]);
                all_labels.push(b);
                label_boxes.push(LabelBox {
                    text: text_s.to_string(),
                    r#box: Rect {
                        x: Num::from_thousandths(b[0]),
                        y: Num::from_thousandths(b[1]),
                        w: Num::from_thousandths(b[2]),
                        h: Num::from_thousandths(b[3]),
                    },
                    position: if k == 0 { "start" } else { "end" }.to_string(),
                });
            }
            if !c.labels.is_empty() {
                let style = self.connector_styles.get(id).cloned().unwrap_or_default();
                for (k, label) in c.labels.iter().enumerate() {
                    let f = label.at.thousandths();
                    let at = match &curve {
                        Some(cv) => {
                            let pts = [
                                [cv.p0.x, cv.p0.y],
                                [cv.p1.x, cv.p1.y],
                                [cv.p2.x, cv.p2.y],
                                [cv.p3.x, cv.p3.y],
                            ]
                            .map(|p| {
                                [
                                    p[0].thousandths() + origin[0],
                                    p[1].thousandths() + origin[1],
                                ]
                            });
                            route::curve_point(&pts, f)
                        }
                        None => labels::point_along(&poly, f),
                    };
                    let spec = self.text_spec(
                        &style,
                        &label.text,
                        false,
                        &format!("connectors.{id}.labels.{k}"),
                    );
                    let l = text::layout(
                        &spec.text,
                        spec.font,
                        Num::from_thousandths(spec.size),
                        Num::from_thousandths(spec.line_height),
                        None,
                        spec.align,
                    );
                    let offset = label
                        .offset
                        .as_ref()
                        .map_or([0, 0], |o| [self.length(&o[0]), self.length(&o[1])]);
                    let b = labels::place(
                        at,
                        offset,
                        [l.width.thousandths(), l.height.thousandths()],
                        label.align,
                    );
                    grow([b[0], b[1]]);
                    grow([b[0] + b[2], b[1] + b[3]]);
                    all_labels.push(b);
                    label_boxes.push(LabelBox {
                        text: label.text.clone(),
                        r#box: Rect {
                            x: Num::from_thousandths(b[0]),
                            y: Num::from_thousandths(b[1]),
                            w: Num::from_thousandths(b[2]),
                            h: Num::from_thousandths(b[3]),
                        },
                        position: label.at.text(),
                    });
                }
            }
            let mut marker_outlines = Markers::default();
            let mut bases: Vec<[i64; 2]> = Vec::new();
            let drawn = effective_ends(
                c,
                &self.connector_styles.get(id).cloned().unwrap_or_default(),
            );
            if let Some(ends) = &drawn {
                let style = self.connector_styles.get(id).cloned().unwrap_or_default();
                let size = match style.0.get("marker.size") {
                    Some(Scalar::Number(n)) => n.thousandths(),
                    _ => 8000,
                };
                for (k, marker) in [(0_usize, ends.from), (1, ends.to)] {
                    let Some(marker) = marker else { continue };
                    let (end, tip) = if k == 0 { (s, s.point) } else { (e, e.point) };
                    let segment = if k == 0 {
                        poly.get(..2)
                    } else {
                        poly.len().checked_sub(2).and_then(|i| poly.get(i..))
                    };
                    // Travel direction at the tip (markers.md M5).
                    let outline = if let Some([a, b]) = segment {
                        let (from, to) = if k == 0 { (b, a) } else { (a, b) };
                        let delta = [to[0] - from[0], to[1] - from[1]];
                        markers::outline_along(marker, tip, delta, size)
                    } else {
                        markers::outline(marker, tip, opposite(end.side), size)
                    };
                    let Some(o) = outline else {
                        continue;
                    };
                    for part in &o.parts {
                        match part {
                            markers::Part::Polygon { points, .. }
                            | markers::Part::Polyline { points } => {
                                for p in points {
                                    grow(*p);
                                }
                            }
                            markers::Part::Circle { center, radius, .. } => {
                                grow([center[0] - radius, center[1] - radius]);
                                grow([center[0] + radius, center[1] + radius]);
                            }
                        }
                    }
                    // Short final segment (markers.md M3); curves have no final segment.
                    if let Some([a, b]) = segment {
                        if labels::length(*a, *b) < markers::extent(marker, size) {
                            let d = Diagnostic::warning(
                                code::ROUTE_MARKER_CLEARANCE,
                                format!(
                                    "The {} segment of connector '{id}' is shorter than its '{}' marker.",
                                    if k == 0 { "first" } else { "last" },
                                    marker.as_str()
                                ),
                            )
                            .with_hint("Lengthen the segment, move the element, or use a smaller 'marker.size'.")
                            .at(self.loc(&format!("connectors.{id}"), "ends"));
                            self.diags.push(d);
                        }
                    }
                    bases.push(o.base);
                    let outline = to_outline(marker, &o);
                    if k == 0 {
                        marker_outlines.start = Some(outline);
                    } else {
                        marker_outlines.end = Some(outline);
                    }
                }
            }
            let att = |e: &End| Att {
                point: pt(local(e.point)),
                side: e.side,
                fraction: Num::from_thousandths(e.fraction),
                spaced: e.place == Placement::Side(None),
            };
            let cstyle = self.connector_styles.get(id).cloned().unwrap_or_default();
            let jsize = match cstyle.0.get("jump.size") {
                Some(Scalar::Number(n)) => n.thousandths(),
                _ => 6000,
            };
            let jshape = match cstyle.0.get("jump.shape") {
                Some(Scalar::Text(t)) => t.clone(),
                _ => "arc".to_string(),
            };
            jump_inputs.push(jumps::Input {
                id: id.as_str(),
                poly: if curve.is_some() { Vec::new() } else { poly },
                setting: c.jumps,
                size: jsize,
                shape: jshape,
                bases,
            });
            jump_owner.push((id.to_string(), origin));
            let radius = match cstyle.0.get("route.radius") {
                Some(Scalar::Number(n)) => n.thousandths(),
                _ => 0,
            };
            let clear = |marker: Option<Marker>| {
                marker.map_or(0, |m| {
                    let size = match cstyle.0.get("marker.size") {
                        Some(Scalar::Number(n)) => n.thousandths(),
                        _ => 8000,
                    };
                    markers::extent(m, size)
                })
            };
            let (start_clear, end_clear) = drawn
                .as_ref()
                .map_or((0, 0), |e| (clear(e.from), clear(e.to)));
            round_inputs.push((radius, start_clear, end_clear));
            out.insert(
                id.to_string(),
                ConnectorGeometry {
                    owner: self
                        .nodes
                        .get(owner)
                        .and_then(|n| n.id)
                        .map_or_else(|| "root".to_string(), ToString::to_string),
                    start: att(s),
                    end: att(e),
                    path,
                    curve,
                    hops: Vec::new(),
                    corners: Vec::new(),
                    markers: marker_outlines,
                    labels: label_boxes,
                },
            );
        }
        if self.aborted() {
            return out;
        }
        for h in jumps::resolve_bounded(&jump_inputs, &all_labels, |n| self.spend(n)) {
            let Some((id, origin)) = jump_owner.get(h.connector) else {
                continue;
            };
            let shift = origin[usize::from(!h.horizontal)];
            if let Some(g) = out.get_mut(id) {
                g.hops.push(Hop::new(
                    h.segment,
                    Num::from_thousandths(h.from - shift),
                    Num::from_thousandths(h.to - shift),
                    Num::from_thousandths(h.size),
                    &h.shape,
                    h.merged,
                ));
            }
        }
        if self.aborted() {
            return out;
        }
        for ((id, _), (radius, start_clear, end_clear)) in jump_owner.iter().zip(&round_inputs) {
            let Some(g) = out.get_mut(id) else { continue };
            if g.curve.is_some() || *radius <= 0 {
                continue;
            }
            let mut poly: Vec<[i64; 2]> = g
                .path
                .first()
                .map(|s| [s.from.x.thousandths(), s.from.y.thousandths()])
                .into_iter()
                .collect();
            poly.extend(
                g.path
                    .iter()
                    .map(|s| [s.to.x.thousandths(), s.to.y.thousandths()]),
            );
            let spans: Vec<corners::HopSpan> = g
                .hops
                .iter()
                .map(|h| corners::HopSpan {
                    segment: h.segment,
                    lo: h.from.thousandths().min(h.to.thousandths()),
                    hi: h.from.thousandths().max(h.to.thousandths()),
                })
                .collect();
            g.corners = corners::corners_for(&poly, &spans, *radius, *start_clear, *end_clear)
                .into_iter()
                .map(|b| Corner {
                    bend: b.bend,
                    from: pt(b.from),
                    control: pt(b.control),
                    to: pt(b.to),
                })
                .collect();
        }
        self.overlaps(&list, &lines);
        self.conn_bounds = bounds;
        out
    }

    /// The bounds of every resolved connector point in diagram space: `[x0, y0, x1, y1]`.
    #[must_use]
    pub fn connector_bounds(&self) -> Option<[i64; 4]> {
        self.conn_bounds
    }
}

/// The fraction along `side` of the point `p` projected on it, clamped to 0..=1000.
fn along_fraction(rect: [i64; 4], side: Side, p: [i64; 2]) -> i64 {
    let (start, len, v) = if matches!(side, Side::Top | Side::Bottom) {
        (rect[0], rect[2], p[0])
    } else {
        (rect[1], rect[3], p[1])
    };
    rdiv(i128::from(v - start) * 1000, i128::from(len)).clamp(0, 1000)
}

impl Engine<'_> {
    /// A value as a coordinate on `axis` in diagram space, for a connector's waypoints and
    /// segment pins. Fixed values and percentages are in the owning container's space.
    fn owner_coord(
        &mut self,
        v: &Value,
        axis: Axis,
        owner: usize,
        origin: [i64; 2],
        s: &End,
        e: &End,
    ) -> i64 {
        match v {
            Value::Fixed(n) => origin[axis.i()] + n.thousandths(),
            Value::Percent(p) => {
                let size = self.content_size(owner, axis, s.node);
                origin[axis.i()] + pct(size, p.thousandths())
            }
            Value::Token(t) => origin[axis.i()] + self.token(t),
            Value::Relative { .. } => self.value_coord(s.node, v, axis),
            Value::EndRelative {
                end,
                negative,
                amount,
            } => {
                let base = match end {
                    End_::Start => s.point[axis.i()],
                    End_::End => e.point[axis.i()],
                };
                let by = match amount {
                    Amount::Fixed(n) => n.thousandths(),
                    Amount::Token(t) => self.token(t),
                };
                base + if *negative { -by } else { by }
            }
            Value::Keyword(_) => origin[axis.i()],
        }
    }
}

impl Engine<'_> {
    /// Every node that is one of `nodes` or an ancestor of one.
    fn ancestors_and_self(&self, nodes: &[usize]) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for &start in nodes {
            let mut n = start;
            while n != 0 && out.insert(n) {
                n = self.parent_of(n);
            }
        }
        out
    }

    /// Warns once per pair of connectors with ends on one element (or slot) whose resolved points
    /// are the same point but were not authored with equal explicit fractions (A5).
    fn coincident_ends(&mut self, list: &[(&Id, &Connector)], ends: &[Option<[End; 2]>]) {
        let mut all: Vec<(usize, &End)> = Vec::new();
        for (i, pair) in ends.iter().enumerate() {
            if let Some(pair) = pair {
                for e in pair {
                    all.push((i, e));
                }
            }
        }
        let mut targets = BTreeMap::<_, Vec<usize>>::new();
        for (i, (_, end)) in all.iter().enumerate() {
            targets
                .entry((end.node, end.slot.as_deref()))
                .or_default()
                .push(i);
        }
        let mut seen: BTreeSet<(usize, usize)> = BTreeSet::new();
        for (x, (i, a)) in all.iter().enumerate() {
            let Some(group) = targets.get(&(a.node, a.slot.as_deref())) else {
                continue;
            };
            for &index in group.iter().skip(group.partition_point(|&k| k <= x)) {
                if self.spend(1) {
                    return;
                }
                let (j, b) = &all[index];
                if i == j {
                    continue;
                }
                if !spacing::coincident(a.point, b.point) {
                    continue;
                }
                let equal_authored = matches!(
                    (a.place, b.place),
                    (Placement::Side(Some(f)), Placement::Side(Some(g))) if f == g && a.side == b.side
                );
                if equal_authored {
                    continue;
                }
                let key = ((*i).min(*j), (*i).max(*j));
                if !seen.insert(key) {
                    continue;
                }
                let (Some((c1, _)), Some((c2, _))) = (list.get(key.0), list.get(key.1)) else {
                    continue;
                };
                if self.spend(WARNING_WORK) {
                    return;
                }
                let d = Diagnostic::warning(
                    code::ANCHOR_COINCIDENT,
                    format!("Connectors '{c1}' and '{c2}' attach to the same point."),
                )
                .with_hint("Give both ends the same explicit '@fraction' to share the point on purpose, or move one end.")
                .at(self.loc(&format!("connectors.{c1}"), "from"))
                .related(self.loc(&format!("connectors.{c2}"), "from"));
                self.diags.push(d);
            }
        }
    }

    /// Warns once per pair of connectors that run collinearly over a positive length (J1.1).
    fn overlaps(&mut self, list: &[(&Id, &Connector)], lines: &[(usize, Vec<[i64; 2]>)]) {
        // (is_horizontal, fixed coordinate) -> (connector, lo, hi)
        let mut runs: Runs = BTreeMap::new();
        for (i, poly) in lines {
            for w in poly.windows(2) {
                let [a, b] = w else { continue };
                if a[1] == b[1] && a[0] != b[0] {
                    runs.entry((true, a[1])).or_default().push((
                        *i,
                        a[0].min(b[0]),
                        a[0].max(b[0]),
                    ));
                } else if a[0] == b[0] && a[1] != b[1] {
                    runs.entry((false, a[0])).or_default().push((
                        *i,
                        a[1].min(b[1]),
                        a[1].max(b[1]),
                    ));
                }
            }
        }
        let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        for group in runs.values_mut() {
            group.sort_unstable_by_key(|(_, lo, _)| *lo);
            for (k, (i, lo, hi)) in group.iter().enumerate() {
                for (j, lo2, hi2) in group.iter().skip(k + 1) {
                    if lo2 >= hi {
                        break;
                    }
                    if self.spend(1) {
                        return;
                    }
                    if i != j
                        && (*hi).min(*hi2) > (*lo).max(*lo2)
                        && pairs.insert(((*i).min(*j), (*i).max(*j)))
                        && self.spend(WARNING_WORK)
                    {
                        return;
                    }
                }
            }
        }
        for (i, j) in pairs {
            let (Some((a, _)), Some((b, _))) = (list.get(i), list.get(j)) else {
                continue;
            };
            let d = Diagnostic::warning(
                code::ROUTE_OVERLAP,
                format!("Connectors '{a}' and '{b}' run along the same line."),
            )
            .with_hint("Attach them at different fractions, or let the ends be spaced evenly.")
            .at(self.loc(&format!("connectors.{a}"), "route"))
            .related(self.loc(&format!("connectors.{b}"), "route"));
            self.diags.push(d);
        }
    }
}

// Pairwise diagnostics allocate messages, locations and related paths. Charge
// their storage too so a dense drawing cannot accumulate millions of warnings.
const WARNING_WORK: u64 = 1024;

// INVARIANT: each projection is a permutation of indices into the immutable
// obstacle slice. Axes 0 and 1 address [x, y, width, height].
type Obstacle = (usize, [i64; 4], Option<&'static str>);

/// Two sorted projections. The widest obstacle bounds how far before the
/// start of the route an intersecting obstacle can begin on either axis.
struct ObstacleIndex<'a> {
    items: &'a [Obstacle],
    axes: [Vec<usize>; 2],
    largest: [i64; 2],
}

impl<'a> ObstacleIndex<'a> {
    fn new(items: &'a [Obstacle]) -> Self {
        let axes = [0, 1].map(|axis| {
            let mut indices: Vec<_> = (0..items.len()).collect();
            indices.sort_unstable_by_key(|&i| items[i].1[axis]);
            indices
        });
        let largest = [0, 1].map(|axis| {
            items
                .iter()
                .map(|(_, r, _)| r[axis + 2])
                .max()
                .unwrap_or_default()
        });
        Self {
            items,
            axes,
            largest,
        }
    }

    fn candidates(&self, poly: &[[i64; 2]]) -> &[usize] {
        let mut best = self.axes[0].as_slice();
        for axis in 0..2 {
            let lo = poly.iter().map(|p| p[axis]).min().unwrap_or_default() - self.largest[axis];
            let hi = poly.iter().map(|p| p[axis]).max().unwrap_or_default();
            let sorted = &self.axes[axis];
            let start = sorted.partition_point(|&i| self.items[i].1[axis] < lo);
            let end = sorted.partition_point(|&i| self.items[i].1[axis] <= hi);
            if let Some(range) = sorted.get(start..end) {
                if range.len() < best.len() {
                    best = range;
                }
            }
        }
        best
    }
}

/// Orthogonal runs keyed by `(is_horizontal, fixed coordinate)`: `(connector, lo, hi)`.
type Runs = BTreeMap<(bool, i64), Vec<(usize, i64, i64)>>;

/// A non-negative-denominator fraction.
#[derive(Clone, Copy)]
struct Frac(i128, i128);

impl Frac {
    fn new(n: i128, d: i128) -> Self {
        if d < 0 { Self(-n, -d) } else { Self(n, d) }
    }

    fn lt(self, o: Self) -> bool {
        self.0 * o.1 < o.0 * self.1
    }

    fn max(self, o: Self) -> Self {
        if self.lt(o) { o } else { self }
    }

    fn min(self, o: Self) -> Self {
        if o.lt(self) { o } else { self }
    }
}

/// True when the segment `a`-`b` passes through the open interior of the box `r`.
fn crosses(a: [i64; 2], b: [i64; 2], r: [i64; 4]) -> bool {
    let (mut lo, mut hi) = (Frac(0, 1), Frac(1, 1));
    for k in 0..2 {
        let (p, d) = (i128::from(a[k]), i128::from(b[k] - a[k]));
        let (min, max) = (i128::from(r[k]), i128::from(r[k] + r[2 + k]));
        if d == 0 {
            if !(min < p && p < max) {
                return false;
            }
        } else {
            let (t1, t2) = (Frac::new(min - p, d), Frac::new(max - p, d));
            let (tl, th) = if t1.lt(t2) { (t1, t2) } else { (t2, t1) };
            lo = lo.max(tl);
            hi = hi.min(th);
        }
    }
    lo.lt(hi)
}

/// The direction opposite to `d`.
const fn opposite(d: Side) -> Side {
    match d {
        Side::Top => Side::Bottom,
        Side::Right => Side::Left,
        Side::Bottom => Side::Top,
        Side::Left => Side::Right,
    }
}

/// An outline as published, in diagram space (like label boxes; paths are in the owner's space).
pub(super) fn to_outline(
    marker: crate::model::connector::Marker,
    o: &markers::Outline,
) -> MarkerOutline {
    let fill = |f: markers::Fill| match f {
        markers::Fill::Line => MarkerFill::Line,
        markers::Fill::None => MarkerFill::None,
    };
    let parts = o
        .parts
        .iter()
        .map(|p| match p {
            markers::Part::Polygon {
                points,
                fill: f,
                join,
            } => MarkerPart::Polygon {
                points: points.iter().map(|q| pt(*q)).collect(),
                fill: fill(*f),
                join: join.then(|| "round".to_string()),
            },
            markers::Part::Polyline { points } => MarkerPart::Polyline {
                points: points.iter().map(|q| pt(*q)).collect(),
            },
            markers::Part::Circle {
                center,
                radius,
                fill: f,
            } => MarkerPart::Circle {
                center: pt(*center),
                radius: Num::from_thousandths(*radius),
                fill: fill(*f),
            },
        })
        .collect();
    MarkerOutline {
        marker: marker.as_str().to_string(),
        parts,
        base: pt(o.base),
    }
}
