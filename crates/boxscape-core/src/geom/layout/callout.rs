//! Callouts, numbered markers and the legend (feature 009). They are resolved after everything
//! else and move nothing.
//!
//! A callout with `at` sits there. Without it, candidates are tried outward from the target in steps,
//! each distance in the preferred direction first, and the first that overlaps nothing and whose
//! lead-line crosses no element wins.

use std::collections::BTreeMap;

use super::connect::to_outline;
use super::{Axis, Engine, TextSpec, num_of, rdiv, text_of};
use crate::diag::{Diagnostic, code};
use crate::geom::result::{
    CalloutGeometry, ConnectorGeometry, ElementGeometry, Leader, LegendEntry, LegendGeometry,
    MarkerBadge, Point, Rect,
};
use crate::geom::text::Align;
use crate::geom::{anchors, markers, text};
use crate::model::attachment::{Anchor, Attachment, Target};
use crate::model::callout::{Callout, CalloutTarget};
use crate::model::connector::{Marker, Side};
use crate::model::element::{Body, Shape};
use crate::model::id::Id;
use crate::model::theme::{Scalar, Style};
use crate::value::{Num, Value};

/// `[x, y, w, h]` in thousandths.
type Box4 = [i64; 4];

const STEP: i64 = 16_000;
const STEPS: i64 = 40;
const SLIDES: [i64; 7] = [0, -24_000, 24_000, -48_000, 48_000, -96_000, 96_000];
const GAP_DEFAULT: i64 = 32_000;
const MAX_WIDTH_DEFAULT: i64 = 200_000;
const BADGE: i64 = 18_000;
const LEGEND_GAP: i64 = 32_000;

/// Everything annotations add to the geometry.
#[derive(Default)]
pub(crate) struct Annotations {
    pub callouts: BTreeMap<String, CalloutGeometry>,
    pub markers: BTreeMap<String, MarkerBadge>,
    pub legend: Option<LegendGeometry>,
}

impl Annotations {
    /// The boxes the canvas must include.
    pub(crate) fn boxes(&self) -> impl Iterator<Item = Rect> + '_ {
        self.callouts
            .values()
            .map(|c| c.r#box)
            .chain(self.markers.values().map(|m| m.r#box))
            .chain(self.legend.iter().map(|l| l.r#box))
    }
}

/// The styles the renderer paints annotations with.
#[derive(Default)]
pub(crate) struct NoteStyles {
    pub callouts: BTreeMap<Id, Style>,
    pub markers: BTreeMap<String, Style>,
    pub legend: Option<Style>,
    /// The badge style of each legend row.
    pub rows: Vec<Style>,
}

/// What a lead-line points at.
struct Aim {
    /// The box to stand clear of; zero-sized for a point.
    rect: Box4,
    /// The exact point, when the target names one.
    point: Option<[i64; 2]>,
    /// The side of the anchor, tried first.
    side: Option<Side>,
    /// The connector targeted: its own labels do not block its lead-line.
    connector: Option<String>,
    /// Where a marker on this target sits when no lead-line decides it.
    badge: [i64; 2],
}

/// Something a callout must not cover.
struct Obstacle {
    what: String,
    rect: Option<Box4>,
    line: Option<[[i64; 2]; 2]>,
    /// The connector whose label this is.
    label_of: Option<String>,
    /// True when lead-lines must not pass through it either.
    solid: bool,
}

fn four(r: Rect) -> Box4 {
    [r.x, r.y, r.w, r.h].map(Num::thousandths)
}

fn mid(r: Box4) -> [i64; 2] {
    [r[0] + r[2] / 2, r[1] + r[3] / 2]
}

fn overlaps(a: Box4, b: Box4) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// True when the segment `a`-`b` passes through the inside of `r`.
fn crosses(a: [i64; 2], b: [i64; 2], r: Box4) -> bool {
    let (left, top, right, bottom) = (r[0], r[1], r[0] + r[2], r[1] + r[3]);
    if a[0].max(b[0]) <= left
        || a[0].min(b[0]) >= right
        || a[1].max(b[1]) <= top
        || a[1].min(b[1]) >= bottom
    {
        return false;
    }
    let turn = |p: [i64; 2]| {
        (i128::from(b[0] - a[0]) * i128::from(p[1] - a[1])
            - i128::from(b[1] - a[1]) * i128::from(p[0] - a[0]))
        .signum()
    };
    let corners = [[left, top], [right, top], [left, bottom], [right, bottom]].map(turn);
    !(corners.iter().all(|&s| s > 0) || corners.iter().all(|&s| s < 0))
}

/// The middle of the side of `r` that faces `from`.
fn facing(r: Box4, from: [i64; 2]) -> [i64; 2] {
    let c = mid(r);
    let (dx, dy) = (i128::from(from[0] - c[0]), i128::from(from[1] - c[1]));
    let (w, h) = (i128::from(r[2].max(1)), i128::from(r[3].max(1)));
    if dx.abs() * h >= dy.abs() * w {
        [if dx >= 0 { r[0] + r[2] } else { r[0] }, c[1]]
    } else {
        [c[0], if dy >= 0 { r[1] + r[3] } else { r[1] }]
    }
}

/// The point a fraction of the way along a connector's polyline.
fn along(c: &ConnectorGeometry, fraction: i64) -> Option<[i64; 2]> {
    let p = |q: Point| [q.x.thousandths(), q.y.thousandths()];
    if let Some(k) = &c.curve {
        // Bernstein weights in thousandths.
        let (t, u) = (i128::from(fraction), 1000 - i128::from(fraction));
        let weights = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
        let points = [p(k.p0), p(k.p1), p(k.p2), p(k.p3)];
        return Some([0, 1].map(|axis| {
            let sum: i128 = weights
                .iter()
                .zip(&points)
                .map(|(w, q)| w * i128::from(q.get(axis).copied().unwrap_or(0)))
                .sum();
            rdiv(sum, 1_000_000_000)
        }));
    }
    let lengths: Vec<i64> = c
        .path
        .iter()
        .map(|s| crate::geom::labels::length(p(s.from), p(s.to)))
        .collect();
    let mut left = rdiv(
        i128::from(lengths.iter().sum::<i64>()) * i128::from(fraction),
        1000,
    );
    for (i, (s, &len)) in c.path.iter().zip(&lengths).enumerate() {
        if left <= len || i + 1 == c.path.len() {
            let (a, b) = (p(s.from), p(s.to));
            let step = |k: usize| {
                let (a, b) = (a.get(k).copied()?, b.get(k).copied()?);
                Some(a + rdiv(i128::from(b - a) * i128::from(left), i128::from(len.max(1))))
            };
            return Some([step(0)?, step(1)?]);
        }
        left -= len;
    }
    None
}

impl Engine<'_> {
    /// Places the markers, then every callout (those with `at` first, so the others can avoid
    /// them), then the legend.
    pub(crate) fn annotations(
        &mut self,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
    ) -> Annotations {
        let mut out = Annotations::default();
        let loaded = self.loaded;
        let Some(diagram) = &loaded.diagram else {
            return out;
        };
        if diagram.callouts.is_empty() && diagram.markers.is_empty() && diagram.legend.is_none() {
            return out;
        }
        let listed = diagram.legend.is_some();
        let mut obstacles = self.obstacles(elements, connectors);

        // Badges that no callout decides: standalone markers, and listed notes with a target.
        let spots = diagram
            .markers
            .iter()
            .map(|(id, m)| (id, m.label.as_str(), &m.target, &m.class, m.style.as_ref()))
            .chain(
                diagram
                    .callouts
                    .iter()
                    .filter(|_| listed)
                    .filter_map(|(id, c)| {
                        let (label, target) = (c.marker.as_deref()?, c.target.as_ref()?);
                        Some((id, label, target, &c.class, c.style.as_ref()))
                    }),
            );
        for (id, label, target, classes, inline) in spots {
            let Some(aim) = self.aim(target, elements, connectors) else {
                continue;
            };
            self.badge(id.as_str(), label, aim.badge, classes, inline, &mut out);
        }
        obstacles.extend(out.markers.iter().map(|(id, m)| Obstacle {
            what: format!("marker '{id}'"),
            rect: Some(four(m.r#box)),
            line: None,
            label_of: None,
            solid: false,
        }));

        self.place_callouts(elements, connectors, &mut obstacles, &mut out);
        self.place_legend(elements, connectors, &mut out);
        out
    }

    fn badge(
        &mut self,
        id: &str,
        label: &str,
        center: [i64; 2],
        classes: &[String],
        inline: Option<&Style>,
        out: &mut Annotations,
    ) {
        let loaded = self.loaded;
        let Some(style) = self.cascade.annotation(loaded, "marker", classes, inline) else {
            return;
        };
        let badge = self.badge_at(id, label, center, &style);
        out.markers.insert(id.to_string(), badge);
        self.note_styles.markers.insert(id.to_string(), style);
    }

    /// A badge centered on `center`.
    fn badge_at(&mut self, id: &str, label: &str, center: [i64; 2], style: &Style) -> MarkerBadge {
        let spec = self.text_spec(style, label, false, &format!("markers.{id}"));
        let layout = self.wrapped(&spec, None);
        let (w, h) = (layout.width.thousandths(), layout.height.thousandths());
        let width = BADGE.max(w + 8_000);
        let at = Point {
            x: Num::from_thousandths(center[0] - w / 2),
            y: Num::from_thousandths(center[1] - h / 2),
        };
        MarkerBadge {
            r#box: Self::rect(center[0] - width / 2, center[1] - BADGE / 2, width, BADGE),
            label: layout.into_box(at, spec.font, spec.substituted),
        }
    }

    fn place_callouts(
        &mut self,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
        obstacles: &mut Vec<Obstacle>,
        out: &mut Annotations,
    ) {
        let loaded = self.loaded;
        let Some(diagram) = &loaded.diagram else {
            return;
        };
        let listed = diagram.legend.is_some();
        let mut sized = Vec::new();
        let mut shared: BTreeMap<String, i64> = BTreeMap::new();
        for (id, c) in &diagram.callouts {
            if listed && c.marker.is_some() {
                continue;
            }
            let Some(style) =
                self.cascade
                    .annotation(loaded, "callout", &c.class, c.style.as_ref())
            else {
                continue;
            };
            let text = match &c.marker {
                Some(n) => format!("{n}. {}", c.text),
                None => c.text.clone(),
            };
            let spec = self.text_spec(&style, &text, false, &format!("callouts.{id}"));
            let pad = Self::style_edges(&style, "padding");
            let max = num_of(&style, "max-width").unwrap_or(MAX_WIDTH_DEFAULT);
            let natural = self.wrapped(&spec, None).width.thousandths() + pad[1] + pad[3];
            let mut width = natural.min(max);
            let group = text_of(&style, "width.share").unwrap_or("none").to_string();
            if group == "none" {
                // Hug the longest wrapped line.
                let fit = self.wrapped(&spec, Some(width - pad[1] - pad[3]));
                width = fit.width.thousandths() + pad[1] + pad[3];
            } else {
                let widest = shared.entry(group.clone()).or_default();
                *widest = (*widest).max(width);
            }
            sized.push((id, c, style, spec, width, group));
        }
        sized.sort_by_key(|(id, c, ..)| (c.at.is_none(), (*id).clone()));
        for (id, c, style, spec, width, group) in sized {
            if self.aborted() {
                break;
            }
            let width = shared.get(&group).copied().unwrap_or(width);
            self.place_one(
                id, c, style, spec, width, elements, connectors, obstacles, out,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn place_one(
        &mut self,
        id: &Id,
        c: &Callout,
        style: Style,
        mut spec: TextSpec,
        width: i64,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
        obstacles: &mut Vec<Obstacle>,
        out: &mut Annotations,
    ) {
        let pad = Self::style_edges(&style, "padding");
        let layout = self.wrapped(&spec, Some(width - pad[1] - pad[3]));
        let size = [width, layout.height.thousandths() + pad[0] + pad[2]];
        let aim = c
            .target
            .as_ref()
            .and_then(|t| self.aim(t, elements, connectors));
        let rect = self.place_callout(id, c, &style, aim.as_ref(), size, obstacles);
        let mut leader = aim.as_ref().map(|a| lead(a, rect, &style));
        // A numbered note's badge takes the place of the end marker.
        if let (Some(label), Some(l)) = (&c.marker, leader.as_mut()) {
            l.marker = None;
            let at = [l.to.x.thousandths(), l.to.y.thousandths()];
            self.badge(id.as_str(), label, at, &c.class, c.style.as_ref(), out);
        }
        // The bar goes where the lead-line leaves the box, and the text hugs it.
        let edge = leader
            .as_ref()
            .map_or(Side::Left, |l| side_of(rect, l.from));
        if !style.0.contains_key("text.align") {
            spec.align = match edge {
                Side::Left => Align::Start,
                Side::Right => Align::End,
                Side::Top | Side::Bottom => Align::Center,
            };
        }
        let layout = self.wrapped(&spec, Some(width - pad[1] - pad[3]));
        let free = width - pad[1] - pad[3] - layout.width.thousandths();
        let shift = match spec.align {
            Align::Start => 0,
            Align::End => free,
            Align::Center => free / 2,
        };
        let at = Point {
            x: Num::from_thousandths(rect[0] + pad[3] + shift),
            y: Num::from_thousandths(rect[1] + pad[0]),
        };
        let thick = num_of(&style, "callout.bar").unwrap_or(0).max(0);
        let bar = (thick > 0).then(|| {
            let [x, y, w, h] = rect;
            let [x, y, w, h] = match edge {
                Side::Left => [x, y, thick, h],
                Side::Right => [x + w - thick, y, thick, h],
                Side::Top => [x, y, w, thick],
                Side::Bottom => [x, y + h - thick, w, thick],
            };
            Self::rect(x, y, w, h)
        });
        obstacles.push(Obstacle {
            what: format!("callout '{id}'"),
            rect: Some(rect),
            line: None,
            label_of: None,
            solid: true,
        });
        if let Some(l) = &leader {
            obstacles.push(Obstacle {
                what: format!("the lead-line of '{id}'"),
                rect: None,
                line: Some([l.from, l.to].map(|p| [p.x.thousandths(), p.y.thousandths()])),
                label_of: None,
                solid: false,
            });
        }
        out.callouts.insert(
            id.to_string(),
            CalloutGeometry {
                r#box: Self::rect(rect[0], rect[1], rect[2], rect[3]),
                text: layout.into_box(at, spec.font, spec.substituted),
                bar,
                leader,
            },
        );
        self.note_styles.callouts.insert(id.clone(), style);
    }

    fn place_legend(
        &mut self,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
        out: &mut Annotations,
    ) {
        let loaded = self.loaded;
        let Some(diagram) = &loaded.diagram else {
            return;
        };
        let Some(legend) = &diagram.legend else {
            return;
        };
        let mut notes: Vec<_> = diagram
            .callouts
            .iter()
            .filter_map(|(id, c)| c.marker.as_deref().map(|label| (label, id, c)))
            .collect();
        // Numbers in numeric order, then everything else by text.
        notes.sort_by_key(|(label, id, _)| {
            let number = label.parse::<u32>().ok();
            (number.is_none(), number, *label, *id)
        });
        let Some(style) =
            self.cascade
                .annotation(loaded, "legend", &legend.class, legend.style.as_ref())
        else {
            return;
        };
        if notes.is_empty() {
            return;
        }
        let pad = Self::style_edges(&style, "padding");
        let max = num_of(&style, "max-width").unwrap_or(MAX_WIDTH_DEFAULT) - pad[1] - pad[3];
        let gap = num_of(&style, "text.gap").unwrap_or(8_000);
        let mut heading = style.clone();
        heading
            .0
            .insert("font.weight".to_string(), Scalar::Text("bold".to_string()));
        let title_spec = self.text_spec(&heading, &legend.title, false, "legend.title");
        let title = self.wrapped(&title_spec, Some(max));
        let mut rows = Vec::new();
        for (label, id, c) in notes {
            let Some(badge_style) =
                self.cascade
                    .annotation(loaded, "marker", &c.class, c.style.as_ref())
            else {
                continue;
            };
            let badge = self.badge_at(id.as_str(), label, [0, 0], &badge_style);
            let spec = self.text_spec(&style, &c.text, false, &format!("callouts.{id}"));
            rows.push((badge, badge_style, spec));
        }
        let column = rows
            .iter()
            .map(|(b, ..)| b.r#box.w.thousandths())
            .max()
            .unwrap_or(BADGE);
        let rows: Vec<_> = rows
            .into_iter()
            .map(|(badge, badge_style, spec)| {
                let text = self.wrapped(&spec, Some(max - column - gap));
                (badge, badge_style, spec, text)
            })
            .collect();
        let inner = rows
            .iter()
            .map(|(.., text)| column + gap + text.width.thousandths())
            .max()
            .unwrap_or(0)
            .max(title.width.thousandths());
        let height = title.height.thousandths()
            + rows
                .iter()
                .map(|(.., text)| gap + text.height.thousandths().max(BADGE))
                .sum::<i64>();
        let size = [inner + pad[1] + pad[3], height + pad[0] + pad[2]];
        let origin = if let Some([ax, ay]) = &legend.at {
            let x = self.diagram_coord(ax, Axis::X);
            let y = self.diagram_coord(ay, Axis::Y);
            [x - size[0] / 2, y - size[1] / 2]
        } else {
            below(elements, connectors, out)
        };
        let point = |x: i64, y: i64| Point {
            x: Num::from_thousandths(x),
            y: Num::from_thousandths(y),
        };
        let x = origin[0] + pad[3];
        let mut y = origin[1] + pad[0];
        let title_height = title.height.thousandths();
        let title = title.into_box(point(x, y), title_spec.font, title_spec.substituted);
        y += title_height;
        let mut entries = Vec::new();
        for (badge, badge_style, spec, text) in rows {
            y += gap;
            let tall = text.height.thousandths().max(BADGE);
            let width = badge.r#box.w.thousandths();
            let shift = [x + column / 2, y + BADGE / 2];
            let marker = MarkerBadge {
                r#box: Self::rect(shift[0] - width / 2, shift[1] - BADGE / 2, width, BADGE),
                label: crate::geom::result::TextBox {
                    at: point(
                        shift[0] + badge.label.at.x.thousandths(),
                        shift[1] + badge.label.at.y.thousandths(),
                    ),
                    ..badge.label
                },
            };
            let nudge = (BADGE - spec.size * 13 / 10).max(0) / 2;
            entries.push(LegendEntry {
                marker,
                text: text.into_box(
                    point(x + column + gap, y + nudge),
                    spec.font,
                    spec.substituted,
                ),
            });
            self.note_styles.rows.push(badge_style);
            y += tall;
        }
        out.legend = Some(LegendGeometry {
            r#box: Self::rect(origin[0], origin[1], size[0], size[1]),
            title,
            entries,
        });
        self.note_styles.legend = Some(style);
    }

    fn wrapped(&mut self, t: &TextSpec, avail: Option<i64>) -> text::TextLayout {
        let _ = self.spend(t.text.chars().count() as u64);
        text::layout(
            &t.text,
            t.font,
            Num::from_thousandths(t.size),
            Num::from_thousandths(t.line_height),
            avail.map(|a| Num::from_thousandths(a.max(0))),
            t.align,
        )
    }

    /// Everything drawn so far: leaf elements whole, containers by their borders and titles.
    fn obstacles(
        &self,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
    ) -> Vec<Obstacle> {
        let mut out = Vec::new();
        let boxed = |what: String, rect: Box4| Obstacle {
            what,
            rect: Some(rect),
            line: None,
            label_of: None,
            solid: false,
        };
        let Some(diagram) = &self.loaded.diagram else {
            return out;
        };
        for f in diagram.walk_elements() {
            let Some(id) = f.id else { continue };
            let Some(e) = elements.get(id.as_str()) else {
                continue;
            };
            let r = four(e.abs);
            let what = format!("element '{id}'");
            if matches!(f.element.body, Body::Container(_)) {
                let [x, y, w, h] = r;
                for edge in [
                    [x, y, w, 1],
                    [x, y + h - 1, w, 1],
                    [x, y, 1, h],
                    [x + w - 1, y, 1, h],
                ] {
                    out.push(boxed(format!("the border of '{id}'"), edge));
                }
                for slot in e.slots.values() {
                    if let Some(t) = &slot.text {
                        let r = [t.at.x, t.at.y, t.width, t.height].map(Num::thousandths);
                        out.push(Obstacle {
                            solid: true,
                            ..boxed(what.clone(), r)
                        });
                    }
                }
            } else {
                out.push(Obstacle {
                    solid: true,
                    ..boxed(what.clone(), r)
                });
            }
            for b in e.badges.values() {
                out.push(boxed(what.clone(), four(b.r#box)));
            }
        }
        for (id, c) in connectors {
            let what = format!("connector '{id}'");
            let p = |q: Point| [q.x.thousandths(), q.y.thousandths()];
            let lines = c
                .path
                .iter()
                .map(|s| [p(s.from), p(s.to)])
                .chain(c.curve.iter().map(|k| [p(k.p0), p(k.p3)]));
            for line in lines {
                out.push(Obstacle {
                    what: what.clone(),
                    rect: None,
                    line: Some(line),
                    label_of: None,
                    solid: false,
                });
            }
            for l in &c.labels {
                out.push(Obstacle {
                    solid: true,
                    label_of: Some(id.clone()),
                    ..boxed(format!("a label of '{id}'"), four(l.r#box))
                });
            }
        }
        out
    }

    fn aim(
        &mut self,
        target: &CalloutTarget,
        elements: &BTreeMap<String, ElementGeometry>,
        connectors: &BTreeMap<String, ConnectorGeometry>,
    ) -> Option<Aim> {
        let at_point = |p: [i64; 2]| Aim {
            rect: [p[0], p[1], 0, 0],
            point: Some(p),
            side: None,
            connector: None,
            badge: p,
        };
        let on_connector = |p: [i64; 2], id: &Id| Aim {
            connector: Some(id.to_string()),
            ..at_point(p)
        };
        let r = match target {
            CalloutTarget::Point(p) => {
                return Some(at_point([
                    self.diagram_coord(&p[0], Axis::X),
                    self.diagram_coord(&p[1], Axis::Y),
                ]));
            }
            CalloutTarget::Ref(r) => r,
        };
        let att = Attachment::from_ref(r).ok()?;
        if let Some(c) = connectors.get(att.id.as_str()) {
            if let Some(f) = att.fraction {
                return along(c, f.thousandths()).map(|p| on_connector(p, &att.id));
            }
            // The midpoint, or the first of these fractions that no label covers.
            let clear = |p: &[i64; 2]| {
                let dot = [p[0] - 6_000, p[1] - 6_000, 12_000, 12_000];
                !c.labels.iter().any(|l| overlaps(dot, four(l.r#box)))
            };
            return [500, 250, 750, 150, 850, 100, 900]
                .into_iter()
                .filter_map(|f| along(c, f))
                .find(clear)
                .or_else(|| along(c, 500))
                .map(|p| on_connector(p, &att.id));
        }
        let node = *self.node_ids.get(&att.id)?;
        let element = elements.get(att.id.as_str())?;
        let row = |name: &str| element.table.as_ref().and_then(|t| t.rows.get(name));
        let (rect, shape, radius) = match &att.target {
            Target::Element => {
                let (shape, radius) = self.shape_of(node);
                (four(element.abs), shape, radius)
            }
            Target::Slot(s) => (four(element.slots.get(s)?.r#box), Shape::default(), 0),
            Target::Row(name) => (four(row(name)?.r#box), Shape::default(), 0),
            Target::Cell(name, column) => (
                four(row(name)?.cells.get(column)?.r#box),
                Shape::default(),
                0,
            ),
        };
        let point = att
            .anchor
            .and_then(|a| anchors::anchor(shape, rect, radius, a.as_str()));
        let side = match att.anchor {
            Some(Anchor::Left) => Some(Side::Left),
            Some(Anchor::Right) => Some(Side::Right),
            Some(Anchor::Top) => Some(Side::Top),
            Some(Anchor::Bottom) => Some(Side::Bottom),
            _ => None,
        };
        let badge = point.unwrap_or_else(|| {
            let [x, y, w, h] = rect;
            match att.target {
                Target::Row(_) | Target::Cell(..) => [x + w, y + h / 2],
                _ => [x + w, y],
            }
        });
        Some(Aim {
            rect,
            point,
            side,
            connector: None,
            badge,
        })
    }

    /// A coordinate of a callout's `at` or point target.
    fn diagram_coord(&mut self, v: &Value, axis: Axis) -> i64 {
        match v {
            Value::Fixed(n) => n.thousandths(),
            Value::Relative { .. } => self.value_coord(0, v, axis),
            _ => 0,
        }
    }

    fn place_callout(
        &mut self,
        id: &Id,
        c: &Callout,
        style: &Style,
        aim: Option<&Aim>,
        size: [i64; 2],
        obstacles: &[Obstacle],
    ) -> Box4 {
        let [w, h] = size;
        let hit = |r: Box4| {
            obstacles.iter().find(|o| {
                o.rect.is_some_and(|b| overlaps(r, b))
                    || o.line.is_some_and(|[a, b]| crosses(a, b, r))
            })
        };
        if let Some([ax, ay]) = &c.at {
            let x = self.diagram_coord(ax, Axis::X);
            let y = self.diagram_coord(ay, Axis::Y);
            let r = [x - w / 2, y - h / 2, w, h];
            if let Some(o) = hit(r) {
                let what = o.what.clone();
                self.callout_warning(
                    id,
                    code::LAYOUT_CALLOUT_OVERLAP,
                    format!("Callout '{id}' covers {what}."),
                    "Move it, or remove 'at' to have it placed beside its target.",
                );
            }
            return r;
        }
        // INVARIANT: the reader requires a target when there is no `at`.
        let Some(aim) = aim else {
            return [0, 0, w, h];
        };
        let gap = num_of(style, "callout.gap").unwrap_or(GAP_DEFAULT);
        let preferred = aim.side.unwrap_or(match text_of(style, "callout.side") {
            Some("left") => Side::Left,
            Some("top") => Side::Top,
            Some("bottom") => Side::Bottom,
            _ => Side::Right,
        });
        let mut sides = vec![preferred];
        sides.extend(
            [Side::Right, Side::Left, Side::Top, Side::Bottom]
                .into_iter()
                .filter(|s| *s != preferred),
        );
        let [x, y, tw, th] = aim.rect;
        let p = aim.point.unwrap_or_else(|| mid(aim.rect));
        let candidate = |side: Side, d: i64, slide: i64| match side {
            Side::Right => [x + tw + d, p[1] + slide - h / 2, w, h],
            Side::Left => [x - d - w, p[1] + slide - h / 2, w, h],
            Side::Top => [p[0] + slide - w / 2, y - d - h, w, h],
            Side::Bottom => [p[0] + slide - w / 2, y + th + d, w, h],
        };
        // An anchor's side is searched to the end before any other side is considered.
        let passes: Vec<&[Side]> = if aim.side.is_some() {
            <[&[Side]; 2]>::from(sides.split_at(1)).to_vec()
        } else {
            vec![&sides]
        };
        for pass in passes {
            for k in 0..STEPS {
                for &side in pass {
                    for slide in SLIDES {
                        if self.spend(1 + obstacles.len() as u64) {
                            return candidate(preferred, gap, 0);
                        }
                        let r = candidate(side, gap + k * STEP, slide);
                        if hit(r).is_some() {
                            continue;
                        }
                        let end = aim.point.unwrap_or_else(|| facing(aim.rect, mid(r)));
                        let start = facing(r, end);
                        let blocked = obstacles
                            .iter()
                            .filter(|o| o.label_of.is_none() || o.label_of != aim.connector)
                            .any(|o| o.solid && o.rect.is_some_and(|b| crosses(start, end, b)));
                        if !blocked {
                            return r;
                        }
                    }
                }
            }
        }
        self.callout_warning(
            id,
            code::LAYOUT_CALLOUT_NO_SPACE,
            format!("No free place was found for callout '{id}'."),
            "Set 'at', shorten the text, or lower 'max-width'.",
        );
        candidate(preferred, gap, 0)
    }

    fn callout_warning(&mut self, id: &Id, code: &str, message: String, hint: &str) {
        let location = self.loaded.spans.location(&format!("callouts.{id}"), true);
        self.diags.push(
            Diagnostic::warning(code, message)
                .with_hint(hint)
                .at(location),
        );
    }
}

/// Below everything drawn, aligned with its left edge.
fn below(
    elements: &BTreeMap<String, ElementGeometry>,
    connectors: &BTreeMap<String, ConnectorGeometry>,
    notes: &Annotations,
) -> [i64; 2] {
    let mut left = i64::MAX;
    let mut bottom = i64::MIN;
    let boxes = elements
        .values()
        .map(|e| e.abs)
        .chain(
            connectors
                .values()
                .flat_map(|c| c.labels.iter().map(|l| l.r#box)),
        )
        .chain(notes.boxes())
        .map(four);
    let points = connectors
        .values()
        .flat_map(|c| c.path.iter().flat_map(|s| [s.from, s.to]))
        .map(|p| [p.x.thousandths(), p.y.thousandths(), 0, 0]);
    for [x, y, _, h] in boxes.chain(points) {
        left = left.min(x);
        bottom = bottom.max(y + h);
    }
    if left == i64::MAX {
        return [0, 0];
    }
    [left, bottom + LEGEND_GAP]
}

/// Which side of `r` the point `p` is on.
fn side_of(r: Box4, p: Point) -> Side {
    let (x, y) = (p.x.thousandths(), p.y.thousandths());
    if x == r[0] {
        Side::Left
    } else if x == r[0] + r[2] {
        Side::Right
    } else if y == r[1] {
        Side::Top
    } else {
        Side::Bottom
    }
}

/// The lead-line from the callout box `rect` to what it aims at, with its end marker.
fn lead(aim: &Aim, rect: Box4, style: &Style) -> Leader {
    let to = aim.point.unwrap_or_else(|| facing(aim.rect, mid(rect)));
    let from = facing(rect, to);
    let size = match style.0.get("marker.size") {
        Some(Scalar::Number(n)) => n.thousandths(),
        _ => 8_000,
    };
    let name = text_of(style, "leader.end").unwrap_or("dot");
    let marker = Marker::ALL
        .into_iter()
        .find(|m| m.as_str() == name)
        .and_then(|m| {
            markers::outline_along(m, to, [to[0] - from[0], to[1] - from[1]], size)
                .map(|o| to_outline(m, &o))
        });
    let point = |p: [i64; 2]| Point {
        x: Num::from_thousandths(p[0]),
        y: Num::from_thousandths(p[1]),
    };
    Leader {
        from: point(from),
        to: point(to),
        marker,
    }
}
