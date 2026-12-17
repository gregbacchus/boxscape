//! Badges: pills centered on outline points of a box (feature 006, contracts/badges.md).
//!
//! A badge never takes part in layout; it is computed from the box's final rectangle.

use crate::diag::{Diagnostic, code};
use crate::geom::anchors;
use crate::geom::num::round_sqrt;
use crate::geom::result::{BadgeGeometry, Point, Rect, TextBox};
use crate::geom::text;
use crate::model::connector::Side;
use crate::model::element::{Body, Position};
use crate::value::Num;

use super::{Engine, num_of, rdiv};

/// One resolved badge, in diagram space.
#[derive(Debug, Clone)]
pub(super) struct BadgeRect {
    pub pos: Position,
    /// `[x, y, w, h]` of the pill.
    pub rect: [i64; 4],
    /// The pill's corner radius, clamped to half its short side.
    pub radius: i64,
    pub text: TextBox,
}

impl BadgeRect {
    pub(super) fn geometry(&self) -> BadgeGeometry {
        let n = Num::from_thousandths;
        BadgeGeometry {
            r#box: Rect {
                x: n(self.rect[0]),
                y: n(self.rect[1]),
                w: n(self.rect[2]),
                h: n(self.rect[3]),
            },
            text: self.text.clone(),
        }
    }
}

impl Engine<'_> {
    /// The badges of node `n`, whose rectangle in diagram space is `abs`, in reading order.
    pub(super) fn compute_badges(&mut self, n: usize, abs: [i64; 4]) -> Vec<BadgeRect> {
        let Some(node) = self.nodes.get(n) else {
            return Vec::new();
        };
        let (
            Some(_),
            Body::Box {
                badge: Some(map), ..
            },
        ) = (node.id, &node.el.body)
        else {
            return Vec::new();
        };
        let (path, map, styles) = (node.path.clone(), map.clone(), node.badge_styles.clone());
        let (shape, node_radius) = self.shape_of(n);
        let mut out = Vec::new();
        for (pos, part) in &map.0 {
            let Some((_, style)) = styles.iter().find(|(p, _)| p == pos) else {
                continue;
            };
            let spec = self.text_spec(style, &part.text, false, &path);
            if self.spend(part.text.chars().count() as u64) {
                break;
            }
            let lay = text::layout(
                &part.text,
                spec.font,
                Num::from_thousandths(spec.size),
                Num::from_thousandths(spec.line_height),
                None,
                text::Align::Start,
            );
            let pad = Self::style_edges(style, "padding");
            let w = lay.width.thousandths() + pad[1] + pad[3];
            let h = lay.height.thousandths() + pad[0] + pad[2];
            let Some(p) = anchors::anchor(shape, abs, node_radius, pos.as_str()) else {
                continue;
            };
            let (x, y) = (p[0] - rdiv(i128::from(w), 2), p[1] - rdiv(i128::from(h), 2));
            let radius = num_of(style, "radius")
                .unwrap_or(0)
                .clamp(0, rdiv(i128::from(w.min(h)), 2));
            let at = Point {
                x: Num::from_thousandths(x + pad[3]),
                y: Num::from_thousandths(y + pad[0]),
            };
            let text = lay.into_box(at, spec.font, spec.substituted);
            out.push(BadgeRect {
                pos: *pos,
                rect: [x, y, w, h],
                radius,
                text,
            });
        }
        out
    }
}

impl Engine<'_> {
    /// Where an end attached at `point` on `side` of node `n` stops when a badge covers that point: the
    /// first point on the badge's outline, met from outside along the side's normal (FR-015).
    pub(super) fn badge_end(&self, n: usize, side: Side, point: [i64; 2]) -> Option<[i64; 2]> {
        let list = self.badges.get(&n)?;
        let b = list.iter().find(|b| {
            let [x, y, w, h] = b.rect;
            point[0] >= x && point[0] <= x + w && point[1] >= y && point[1] <= y + h
        })?;
        let [x0, y0, w, h] = b.rect;
        let (x1, y1) = (x0 + w, y0 + h);
        let r = b.radius;
        // The distance past the straight part of an edge, along that edge.
        let past = |v: i64, lo: i64, hi: i64| {
            if v < lo + r {
                lo + r - v
            } else if v > hi - r {
                v - (hi - r)
            } else {
                0
            }
        };
        let arc = |d: i64| {
            let sq = i128::from(r) * i128::from(r) - i128::from(d) * i128::from(d);
            u128::try_from(sq).map_or(0, |q| i64::try_from(round_sqrt(q, 1)).unwrap_or(0))
        };
        Some(match side {
            Side::Top => [point[0], y0 + r - arc(past(point[0], x0, x1))],
            Side::Bottom => [point[0], y1 - r + arc(past(point[0], x0, x1))],
            Side::Left => [x0 + r - arc(past(point[1], y0, y1)), point[1]],
            Side::Right => [x1 - r + arc(past(point[1], y0, y1)), point[1]],
        })
    }
}

impl Engine<'_> {
    /// Warns for each badge of node `n` whose pill overlaps the node's own text block (FR-014).
    pub(super) fn badge_overlaps(&mut self, n: usize, placed: &[BadgeRect], texts: &[&TextBox]) {
        let path = self
            .nodes
            .get(n)
            .map(|nd| nd.path.clone())
            .unwrap_or_default();
        for b in placed {
            let [x, y, w, h] = b.rect;
            let hit = texts.iter().any(|t| {
                let (tx, ty) = (t.at.x.thousandths(), t.at.y.thousandths());
                let (tr, tb) = (tx + t.width.thousandths(), ty + t.height.thousandths());
                x < tr && x + w > tx && y < tb && y + h > ty
            });
            if hit {
                let d = Diagnostic::warning(
                    code::LAYOUT_BADGE_OVERLAP,
                    format!(
                        "The {} badge of '{}' covers the text of the box.",
                        b.pos.as_str(),
                        self.name(n)
                    ),
                )
                .with_hint("Move the badge to another position, or give the box more room.")
                .at(self.loc(&path, "badge"));
                self.diags.push(d);
            }
        }
    }
}
