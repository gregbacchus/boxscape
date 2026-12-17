//! Even spacing of connector ends along a side (specs/002-geometry-resolution/contracts/
//! anchors-and-spacing.md A3 to A5).
//!
//! Positions are fractions of the side length in thousandths. These functions are pure; the
//! connector stage collects the ends per target box and side, then calls them.

use std::cmp::Ordering;

use crate::model::connector::Side;

/// Which end of a connector an attachment is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EndRole {
    /// The `from` end.
    Start,
    /// The `to` end.
    End,
}

/// An unpositioned end on a side, with its ordering key (A4 rule 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpacedEnd<'a> {
    /// The other end's box centre projected on the side axis.
    pub along: i64,
    /// The connector id.
    pub connector: &'a str,
    /// Start before end.
    pub role: EndRole,
}

impl SpacedEnd<'_> {
    fn key(&self) -> (i64, &str, EndRole) {
        (self.along, self.connector, self.role)
    }
}

/// `round(a / d)`, halves away from zero, for non-negative operands.
fn rdiv(a: i64, d: i64) -> i64 {
    if d == 0 { 0 } else { (2 * a + d) / (2 * d) }
}

/// The positions of `n` unpositioned ends, ascending, given the distinct explicit fractions
/// already on the side (A4 steps 3 to 5).
#[must_use]
pub fn spaced_fractions(explicit: &[i64], n: usize) -> Vec<i64> {
    if n == 0 {
        return Vec::new();
    }
    let mut cuts: Vec<i64> = explicit.iter().map(|f| (*f).clamp(0, 1000)).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut bounds = Vec::with_capacity(cuts.len() + 2);
    bounds.push(0);
    bounds.extend(cuts);
    bounds.push(1000);
    // Intervals as (start, length, count, remainder).
    let n_i = i64::try_from(n).unwrap_or(i64::MAX / 1000);
    let mut intervals: Vec<(i64, i64, i64, i64)> = bounds
        .iter()
        .zip(bounds.iter().skip(1))
        .map(|(lo, hi)| {
            let len = hi - lo;
            (*lo, len, n_i * len / 1000, n_i * len % 1000)
        })
        .collect();
    let mut extra = n_i - intervals.iter().map(|i| i.2).sum::<i64>();
    let mut order: Vec<usize> = (0..intervals.len()).collect();
    // Largest remainder first; ties to the lower interval.
    order.sort_by_key(|i| (std::cmp::Reverse(intervals.get(*i).map_or(0, |v| v.3)), *i));
    for i in order {
        if extra <= 0 {
            break;
        }
        if let Some(v) = intervals.get_mut(i) {
            v.2 += 1;
            extra -= 1;
        }
    }
    let mut out = Vec::with_capacity(n);
    for (start, len, m, _) in intervals {
        for i in 1..=m {
            out.push(start + rdiv(len * i, m + 1));
        }
    }
    out
}

/// The resolved fraction of each end, in the order the ends were given. The result does not
/// depend on that order: ends are ranked by [`SpacedEnd`]'s key, then given the positions of
/// [`spaced_fractions`] in ascending order.
#[must_use]
pub fn assign(explicit: &[i64], ends: &[SpacedEnd<'_>]) -> Vec<i64> {
    let positions = spaced_fractions(explicit, ends.len());
    let mut order: Vec<(usize, &SpacedEnd<'_>)> = ends.iter().enumerate().collect();
    order.sort_by(|a, b| a.1.key().cmp(&b.1.key()));
    let mut out = vec![0; ends.len()];
    for (rank, (idx, _)) in order.into_iter().enumerate() {
        if let (Some(slot), Some(pos)) = (out.get_mut(idx), positions.get(rank)) {
            *slot = *pos;
        }
    }
    out
}

/// The side an end attaches to when none is named: the dominant axis from this element's box
/// centre toward the other end's, with ties resolved right, bottom, left, top (A3).
///
/// `dx` and `dy` are the vector between the two box centres.
#[must_use]
pub fn default_side(dx: i64, dy: i64) -> Side {
    let (ax, ay) = (dx.abs(), dy.abs());
    let horizontal = if dx < 0 { Side::Left } else { Side::Right };
    let vertical = if dy < 0 { Side::Top } else { Side::Bottom };
    match ax.cmp(&ay) {
        Ordering::Greater => horizontal,
        Ordering::Less => vertical,
        // Tie: the first of right, bottom, left, top among the two candidates.
        Ordering::Equal => {
            if horizontal == Side::Right {
                Side::Right
            } else if vertical == Side::Bottom {
                Side::Bottom
            } else {
                Side::Left
            }
        }
    }
}

/// Two resolved points closer than 0.5 units on both axes are "the same point" (A5).
#[must_use]
pub fn coincident(a: [i64; 2], b: [i64; 2]) -> bool {
    (a[0] - b[0]).abs() <= 500 && (a[1] - b[1]).abs() <= 500
}
