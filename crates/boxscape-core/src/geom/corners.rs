//! Rounded connector bends (specs/003-modern-themes/contracts/connector-rounding.md).
//!
//! Pure integer geometry. A bend between two axis-aligned segments is replaced, for drawing, by a
//! quadratic Bézier from a point `d` before the vertex to a point `d` after it, with the vertex as
//! control point. The route itself is not changed; this module only derives the three points.

// INVARIANT: points are `[i64; 2]` and `poly` indices are bounded by the loops below, so the constant
// axis indices and the vertex indices cannot panic.
#![allow(clippy::indexing_slicing)]

/// A hop on one path segment, as the coordinates it spans along the segment's own axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HopSpan {
    /// Index of the path segment (`poly[segment]` to `poly[segment + 1]`).
    pub segment: usize,
    /// Smaller coordinate of the span.
    pub lo: i64,
    /// Larger coordinate of the span.
    pub hi: i64,
}

/// One rounded bend, in thousandths of a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bend {
    /// Index of the vertex in the polyline (the first bend is 1).
    pub bend: usize,
    /// Where the curve starts, on the incoming segment.
    pub from: [i64; 2],
    /// The control point: the original vertex.
    pub control: [i64; 2],
    /// Where the curve ends, on the outgoing segment.
    pub to: [i64; 2],
}

fn aligned(a: [i64; 2], b: [i64; 2]) -> bool {
    (a[0] == b[0]) != (a[1] == b[1])
}

fn len(a: [i64; 2], b: [i64; 2]) -> i64 {
    (b[0] - a[0]).abs() + (b[1] - a[1]).abs()
}

/// The distance from the vertex `q` to the nearest hop edge on `segment`, or `whole` when it has none.
fn free(hops: &[HopSpan], segment: usize, axis: usize, q: [i64; 2], whole: i64) -> i64 {
    let c = q[axis];
    hops.iter()
        .filter(|h| h.segment == segment)
        .map(|h| {
            if c >= h.hi {
                c - h.hi
            } else if c <= h.lo {
                h.lo - c
            } else {
                0
            }
        })
        .fold(whole, i64::min)
}

/// The rounded bends of `poly` for `radius`.
///
/// `start_clear` and `end_clear` are how far the first and last segment must stay straight for an
/// end marker (0 without one). Vertices whose two segments are not both axis-aligned and non-zero
/// stay sharp, as do vertices where the clamped distance is not positive.
#[must_use]
pub fn corners_for(
    poly: &[[i64; 2]],
    hops: &[HopSpan],
    radius: i64,
    start_clear: i64,
    end_clear: i64,
) -> Vec<Bend> {
    let mut out = Vec::new();
    if radius <= 0 || poly.len() < 3 {
        return out;
    }
    let last_segment = poly.len() - 2;
    for v in 1..poly.len() - 1 {
        let (p, q, r) = (poly[v - 1], poly[v], poly[v + 1]);
        if !aligned(p, q) || !aligned(q, r) {
            continue;
        }
        let (lin, lout) = (len(p, q), len(q, r));
        let mut half_in = lin / 2;
        let mut half_out = lout / 2;
        if v == 1 {
            half_in = half_in.min((lin - start_clear).max(0));
        }
        if v == last_segment {
            half_out = half_out.min((lout - end_clear).max(0));
        }
        let d = radius
            .min(half_in)
            .min(half_out)
            .min(free(hops, v - 1, usize::from(p[0] == q[0]), q, lin))
            .min(free(hops, v, usize::from(q[0] == r[0]), q, lout));
        if d <= 0 {
            continue;
        }
        let (ux, uy) = ((q[0] - p[0]).signum(), (q[1] - p[1]).signum());
        let (wx, wy) = ((r[0] - q[0]).signum(), (r[1] - q[1]).signum());
        out.push(Bend {
            bend: v,
            from: [q[0] - ux * d, q[1] - uy * d],
            control: q,
            to: [q[0] + wx * d, q[1] + wy * d],
        });
    }
    out
}
