//! Line jumps (specs/002-geometry-resolution/contracts/routes-and-jumps.md J1).
//!
//! Pure and order independent: crossings are found over every pair of segments, the decision for
//! each depends only on the two connectors' ids and settings, and results are sorted.

// INVARIANT: points are `[i64; 2]` and boxes `[i64; 4]`, so the constant indices cannot panic.
#![allow(clippy::indexing_slicing)]

use crate::model::connector::Jumps;

/// One connector as the jump stage sees it, in diagram space.
#[derive(Debug, Clone)]
pub struct Input<'a> {
    /// The connector id.
    pub id: &'a str,
    /// Its path points (empty for curves, which never take part).
    pub poly: Vec<[i64; 2]>,
    /// The `jumps` property (`None` is `auto`).
    pub setting: Option<Jumps>,
    /// `jump.size`.
    pub size: i64,
    /// `jump.shape`.
    pub shape: String,
    /// The base points of its end markers.
    pub bases: Vec<[i64; 2]>,
}

/// A resolved hop, in diagram space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HopOut {
    /// Index of the hopping connector in the input.
    pub connector: usize,
    /// Index of the hopping segment.
    pub segment: usize,
    /// True when the segment is horizontal (the span is in x), false when vertical (in y).
    pub horizontal: bool,
    /// Span start.
    pub from: i64,
    /// Span end.
    pub to: i64,
    /// Hop size.
    pub size: i64,
    /// Hop shape.
    pub shape: String,
    /// True when crossings were merged.
    pub merged: bool,
}

#[derive(Clone, Copy)]
struct Seg {
    conn: usize,
    idx: usize,
    /// The fixed coordinate (y for horizontal, x for vertical).
    at: i64,
    lo: i64,
    hi: i64,
}

fn rdiv2(v: i64) -> i64 {
    // round(v / 2), halves away from zero
    let n = i128::from(v);
    let q = (2 * n.abs() + 2) / 4;
    i64::try_from(if n < 0 { -q } else { q }).unwrap_or(0)
}

fn segments(inputs: &[Input<'_>]) -> (Vec<Seg>, Vec<Seg>) {
    let (mut hs, mut vs) = (Vec::new(), Vec::new());
    for (conn, i) in inputs.iter().enumerate() {
        for (idx, w) in i.poly.windows(2).enumerate() {
            let [a, b] = w else { continue };
            if a[1] == b[1] && a[0] != b[0] {
                hs.push(Seg {
                    conn,
                    idx,
                    at: a[1],
                    lo: a[0].min(b[0]),
                    hi: a[0].max(b[0]),
                });
            } else if a[0] == b[0] && a[1] != b[1] {
                vs.push(Seg {
                    conn,
                    idx,
                    at: a[0],
                    lo: a[1].min(b[1]),
                    hi: a[1].max(b[1]),
                });
            }
        }
    }
    (hs, vs)
}

/// Vertical segments whose x is strictly inside this horizontal run.
fn candidates<'a>(h: &Seg, verticals: &'a [Seg]) -> &'a [Seg] {
    let start = verticals.partition_point(|v| v.at <= h.lo);
    let end = verticals.partition_point(|v| v.at < h.hi);
    // INVARIANT: segments() stores only runs with lo < hi, and the slice is sorted by x.
    &verticals[start..end]
}

/// The number of horizontal-by-vertical candidate pairs.
#[must_use]
pub fn work(inputs: &[Input<'_>]) -> u64 {
    let (hs, mut vs) = segments(inputs);
    vs.sort_unstable_by_key(|v| v.at);
    hs.iter().map(|h| candidates(h, &vs).len() as u64).sum()
}

/// Which connector hops at a crossing: `Some(true)` the one with the horizontal segment.
fn horizontal_hops(a: (&str, Option<Jumps>), b: (&str, Option<Jumps>)) -> Option<bool> {
    if a.1 == Some(Jumps::None) || b.1 == Some(Jumps::None) {
        return None;
    }
    // Each request names who should hop.
    let from_a = match a.1 {
        Some(Jumps::Over) => Some(true),
        Some(Jumps::Under) => Some(false),
        _ => None,
    };
    let from_b = match b.1 {
        Some(Jumps::Over) => Some(false),
        Some(Jumps::Under) => Some(true),
        _ => None,
    };
    Some(match (from_a, from_b) {
        (None, None) => true,
        (Some(x), None) | (None, Some(x)) => x,
        (Some(x), Some(y)) if x == y => x,
        // A conflict: the lexicographically smaller id hops.
        _ => a.0 < b.0,
    })
}

/// Squared distance from point `p` to the span `lo..hi` on the line at `at`.
fn dist2(p: [i64; 2], horizontal: bool, at: i64, lo: i64, hi: i64) -> i128 {
    let (along, across) = if horizontal {
        (p[0], p[1])
    } else {
        (p[1], p[0])
    };
    let d_along = i128::from((lo - along).max(along - hi).max(0));
    let d_across = i128::from((across - at).abs());
    d_along * d_along + d_across * d_across
}

/// True when the span passes through the open interior of the box `r`.
fn hits_box(horizontal: bool, at: i64, lo: i64, hi: i64, r: [i64; 4]) -> bool {
    let (a0, a1, c0, c1) = if horizontal {
        (r[0], r[0] + r[2], r[1], r[1] + r[3])
    } else {
        (r[1], r[1] + r[3], r[0], r[0] + r[2])
    };
    c0 < at && at < c1 && lo < a1 && hi > a0
}

/// Resolves every hop.
#[must_use]
pub fn resolve(inputs: &[Input<'_>], labels: &[[i64; 4]]) -> Vec<HopOut> {
    resolve_bounded(inputs, labels, |_| false)
}

pub(super) fn resolve_bounded(
    inputs: &[Input<'_>],
    labels: &[[i64; 4]],
    mut exhausted: impl FnMut(u64) -> bool,
) -> Vec<HopOut> {
    let (hs, mut vs) = segments(inputs);
    vs.sort_unstable_by_key(|v| v.at);
    // (connector, segment, horizontal) -> spans
    let mut found: std::collections::BTreeMap<(usize, usize, bool), Vec<(i64, i64)>> =
        std::collections::BTreeMap::new();
    for h in &hs {
        let verticals = candidates(h, &vs);
        if exhausted(verticals.len() as u64) {
            return Vec::new();
        }
        for v in verticals {
            if h.conn == v.conn {
                continue;
            }
            // strictly inside both segments
            if !(v.lo < h.at && h.at < v.hi) {
                continue;
            }
            let (Some(a), Some(b)) = (inputs.get(h.conn), inputs.get(v.conn)) else {
                continue;
            };
            let Some(horizontal) = horizontal_hops((a.id, a.setting), (b.id, b.setting)) else {
                continue;
            };
            let (hopper, seg, center, along_horizontal) = if horizontal {
                (a, h, v.at, true)
            } else {
                (b, v, h.at, false)
            };
            let half = rdiv2(hopper.size);
            let (lo, hi) = (center - half, center + half);
            let near = |p: [i64; 2]| {
                dist2(p, along_horizontal, seg.at, lo, hi)
                    < i128::from(hopper.size) * i128::from(hopper.size)
            };
            let bends = hopper
                .poly
                .get(1..hopper.poly.len().saturating_sub(1))
                .unwrap_or_default();
            if exhausted((bends.len() + hopper.bases.len()) as u64) {
                return Vec::new();
            }
            if bends.iter().any(|p| near(*p)) || hopper.bases.iter().any(|p| near(*p)) {
                continue;
            }
            if exhausted(labels.len() as u64) {
                return Vec::new();
            }
            if labels
                .iter()
                .any(|r| hits_box(along_horizontal, seg.at, lo, hi, *r))
            {
                continue;
            }
            // Bound storage for pending spans and the resulting hop objects.
            if exhausted(64) {
                return Vec::new();
            }
            found
                .entry((seg.conn, seg.idx, along_horizontal))
                .or_default()
                .push((lo, hi));
        }
    }
    let mut out = Vec::new();
    for ((conn, segment, horizontal), mut spans) in found {
        spans.sort_unstable();
        let mut merged: Vec<(i64, i64, bool)> = Vec::new();
        for (lo, hi) in spans {
            match merged.last_mut() {
                Some(last) if lo <= last.1 => {
                    last.1 = last.1.max(hi);
                    last.2 = true;
                }
                _ => merged.push((lo, hi, false)),
            }
        }
        let Some(input) = inputs.get(conn) else {
            continue;
        };
        for (from, to, was_merged) in merged {
            out.push(HopOut {
                connector: conn,
                segment,
                horizontal,
                from,
                to,
                size: input.size,
                shape: input.shape.clone(),
                merged: was_merged,
            });
        }
    }
    out
}

#[cfg(test)]
#[test]
fn disjoint_segment_ranges_cost_no_pair_checks() {
    let make = |poly| Input {
        id: "x",
        poly,
        setting: None,
        size: 1,
        shape: String::new(),
        bases: Vec::new(),
    };
    assert_eq!(
        work(&[make(vec![[0, 0], [5, 0]]), make(vec![[9, -5], [9, 5]])]),
        0
    );
}
