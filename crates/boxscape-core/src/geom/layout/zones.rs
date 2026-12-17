//! Text zones: several texts in one box, their fit sizing and placement
//! (feature 006, contracts/text-zones.md).

use std::rc::Rc;

use crate::geom::result::{Point, TextBox};
use crate::geom::text::{self, TextLayout};
use crate::model::element::Position;
use crate::value::Num;

use super::{Axis, Engine, num_of, rdiv};

/// The default `text.gap` (`$space.2`).
const GAP_DEFAULT: i64 = 8_000;

/// One laid-out zone.
#[derive(Debug)]
pub(super) struct ZoneLayout {
    pub pos: Position,
    pub layout: Rc<TextLayout>,
    pub font: text::Font,
    pub substituted: bool,
}

/// The row (0 top, 1 middle, 2 bottom) and column (0 left, 1 center, 2 right) of a position.
const fn cell(p: Position) -> (usize, usize) {
    match p {
        Position::TopLeft => (0, 0),
        Position::Top => (0, 1),
        Position::TopRight => (0, 2),
        Position::Left => (1, 0),
        Position::Center => (1, 1),
        Position::Right => (1, 2),
        Position::BottomLeft => (2, 0),
        Position::Bottom => (2, 1),
        Position::BottomRight => (2, 2),
    }
}

/// Widths of one row: `[left, center, right]`, `None` where it has no text.
type Row = [Option<i64>; 3];

/// The horizontal need of one row (contract text-zones, "Fit width").
fn row_need(row: &Row, gap: i64) -> i64 {
    let [l, c, r] = *row;
    match (l, c, r) {
        (None, None, None) => 0,
        (None, Some(c), None) => c,
        (l, Some(c), r) => c + 2 * (l.unwrap_or(0).max(r.unwrap_or(0)) + gap),
        (Some(l), None, Some(r)) => l + gap + r,
        (Some(w), None, None) | (None, None, Some(w)) => w + gap,
    }
}

/// The vertical need of the three row heights (contract text-zones, "Fit height").
fn column_need(h: [Option<i64>; 3], gap: i64) -> i64 {
    let [t, m, b] = h;
    match (t, m, b) {
        (None, None, None) => 0,
        (None, Some(m), None) => m,
        (t, Some(m), b) => m + 2 * (t.unwrap_or(0).max(b.unwrap_or(0)) + gap),
        (Some(t), None, Some(b)) => t + gap + b,
        (Some(h), None, None) | (None, None, Some(h)) => h + gap,
    }
}

// INVARIANT: `cell` returns a row and a column in 0..3, so indexing the 3 x 3 arrays cannot panic.
impl Engine<'_> {
    fn gap_of(&self, n: usize) -> i64 {
        self.nodes
            .get(n)
            .and_then(|nd| num_of(&nd.style, "text.gap"))
            .unwrap_or(GAP_DEFAULT)
            .max(0)
    }

    /// Every zone of box `n` laid out (the center included), in reading order.
    pub(super) fn zone_layouts(&mut self, n: usize) -> Rc<Vec<ZoneLayout>> {
        if let Some(z) = self.zone_cache.get(&n) {
            return Rc::clone(z);
        }
        let out = Rc::new(self.zone_layouts_uncached(n));
        self.zone_cache.insert(n, Rc::clone(&out));
        out
    }

    fn zone_layouts_uncached(&mut self, n: usize) -> Vec<ZoneLayout> {
        let gap = self.gap_of(n);
        let avail = self.text_avail(n);
        let mut specs: Vec<(Position, &super::TextSpec)> = Vec::new();
        let Some(node) = self.nodes.get(n) else {
            return Vec::new();
        };
        if let Some(t) = &node.text {
            specs.push((Position::Center, t));
        }
        for (p, t) in &node.zones {
            specs.push((*p, t));
        }
        specs.sort_by_key(|(p, _)| *p);
        let measure = |t: &super::TextSpec, a: Option<i64>| {
            text::layout(
                &t.text,
                t.font,
                Num::from_thousandths(t.size),
                Num::from_thousandths(t.line_height),
                a.map(|v| Num::from_thousandths(v.max(0))),
                t.align,
            )
        };
        let natural: Vec<(Position, i64)> = specs
            .iter()
            .map(|(p, t)| (*p, measure(t, None).width.thousandths()))
            .collect();
        let width_at = |row: usize, col: usize| {
            natural
                .iter()
                .find(|(p, _)| cell(*p) == (row, col))
                .map(|(_, w)| *w)
        };
        let mut chars = 0u64;
        let mut out = Vec::new();
        for (pos, t) in &specs {
            chars += t.text.chars().count() as u64;
            let (row, col) = cell(*pos);
            let (l, c, r) = (width_at(row, 0), width_at(row, 1), width_at(row, 2));
            let limit = avail.map(|w| match col {
                1 => match (l, r) {
                    (None, None) => w,
                    (l, r) => w - 2 * (l.unwrap_or(0).max(r.unwrap_or(0)) + gap),
                },
                side => {
                    let other = if side == 0 { r } else { l };
                    match (c, other) {
                        (Some(c), _) => rdiv(i128::from(w - c), 2) - gap,
                        (None, Some(o)) => w - o - gap,
                        (None, None) => w - gap,
                    }
                }
            });
            out.push(ZoneLayout {
                pos: *pos,
                layout: Rc::new(measure(t, limit)),
                font: t.font,
                substituted: t.substituted,
            });
        }
        let _ = self.spend(chars);
        out
    }

    /// The extent of box `n`'s zones on `axis` before padding (contract text-zones).
    pub(super) fn zone_need(&mut self, n: usize, axis: Axis) -> i64 {
        let gap = self.gap_of(n);
        let zones = self.zone_layouts(n);
        let mut rows: [Row; 3] = [[None; 3]; 3];
        let mut heights: [Option<i64>; 3] = [None; 3];
        for z in zones.iter() {
            let (r, c) = cell(z.pos);
            rows[r][c] = Some(z.layout.width.thousandths());
            let h = z.layout.height.thousandths();
            heights[r] = Some(heights[r].map_or(h, |v| v.max(h)));
        }
        if axis == Axis::X {
            rows.iter().map(|r| row_need(r, gap)).max().unwrap_or(0)
        } else {
            column_need(heights, gap)
        }
    }

    /// Places every zone of box `n` inside `content` (`[x, y, w, h]`, diagram space), in reading order.
    pub(super) fn zone_boxes(&mut self, n: usize, content: [i64; 4]) -> Vec<(Position, TextBox)> {
        let zones = self.zone_layouts(n);
        let mut heights = [0i64; 3];
        for z in zones.iter() {
            let (r, _) = cell(z.pos);
            heights[r] = heights[r].max(z.layout.height.thousandths());
        }
        let [x, y, w, h] = content;
        zones
            .iter()
            .map(|z| {
                let (r, c) = cell(z.pos);
                let bw = z.layout.width.thousandths();
                let px = match c {
                    0 => x,
                    1 => x + rdiv(i128::from(w - bw), 2),
                    _ => x + w - bw,
                };
                let py = match r {
                    0 => y,
                    1 => y + rdiv(i128::from(h - heights[1]), 2),
                    _ => y + h - heights[2],
                };
                let at = Point {
                    x: Num::from_thousandths(px),
                    y: Num::from_thousandths(py),
                };
                (
                    z.pos,
                    (*z.layout).clone().into_box(at, z.font, z.substituted),
                )
            })
            .collect()
    }

    /// True when any zone of `n` could not fit the width it was given, or the zones are taller than
    /// `content_height`.
    pub(super) fn zones_overflow(&mut self, n: usize, content_height: Option<i64>) -> bool {
        let zones = self.zone_layouts(n);
        if zones.iter().any(|z| z.layout.overflow) {
            return true;
        }
        match content_height {
            Some(ch) => self.zone_need(n, Axis::Y) > ch,
            None => false,
        }
    }
}
