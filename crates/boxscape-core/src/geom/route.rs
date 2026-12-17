//! Connector routes (specs/002-geometry-resolution/contracts/routes-and-jumps.md R1, R2, R5).
//!
//! These functions are pure: a default route depends only on its two ends. Points are
//! `[x, y]` in thousandths; a [`Side`] doubles as the outward direction of an attachment.

// INVARIANT: points are `[i64; 2]` and every axis index below is 0 or 1, so indexing cannot panic.
#![allow(clippy::many_single_char_names, clippy::indexing_slicing)]

use crate::geom::num::ALIGNED_TOLERANCE;
use crate::model::connector::Side;

/// The unit vector of a direction (`y` grows downward).
const fn unit(d: Side) -> [i64; 2] {
    match d {
        Side::Top => [0, -1],
        Side::Right => [1, 0],
        Side::Bottom => [0, 1],
        Side::Left => [-1, 0],
    }
}

const fn horizontal(d: Side) -> bool {
    matches!(d, Side::Left | Side::Right)
}

const fn opposite(a: Side, b: Side) -> bool {
    let (u, v) = (unit(a), unit(b));
    u[0] == -v[0] && u[1] == -v[1]
}

fn dot(a: [i64; 2], u: [i64; 2]) -> i64 {
    a[0] * u[0] + a[1] * u[1]
}

fn sub(a: [i64; 2], b: [i64; 2]) -> [i64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn step(p: [i64; 2], d: Side, by: i64) -> [i64; 2] {
    let u = unit(d);
    [p[0] + u[0] * by, p[1] + u[1] * by]
}

/// `round(a / d)`, halves away from zero.
fn rdiv(a: i128, d: i128) -> i64 {
    if d == 0 {
        return 0;
    }
    let q = (2 * a.abs() + d.abs()) / (2 * d.abs());
    let q = if (a < 0) == (d < 0) { q } else { -q };
    i64::try_from(q).unwrap_or(if q < 0 { i64::MIN } else { i64::MAX })
}

fn mid(a: i64, b: i64) -> i64 {
    rdiv(i128::from(a) + i128::from(b), 2)
}

/// Removes zero-length segments and merges consecutive collinear ones (R2 rule 7).
#[must_use]
pub fn simplify(points: &[[i64; 2]]) -> Vec<[i64; 2]> {
    let mut out: Vec<[i64; 2]> = Vec::with_capacity(points.len());
    for p in points {
        if out.last() == Some(p) {
            continue;
        }
        while let [.., a, b] = out.as_slice() {
            let same_x = a[0] == b[0] && b[0] == p[0];
            let same_y = a[1] == b[1] && b[1] == p[1];
            // Merge only when the three points continue in one direction.
            let forward = (b[0] - a[0]) * (p[0] - b[0]) + (b[1] - a[1]) * (p[1] - b[1]) > 0;
            if (same_x || same_y) && forward {
                out.pop();
            } else {
                break;
            }
        }
        out.push(*p);
    }
    out
}

/// The default elbow route from `s` (leaving along `ds`) to `e` (entered against `de`), as a
/// polyline of points after [`simplify`]. `stub` is the `route.stub` length.
#[must_use]
pub fn elbow(s: [i64; 2], ds: Side, e: [i64; 2], de: Side, stub: i64) -> Vec<[i64; 2]> {
    let ud = unit(ds);
    let main_h = horizontal(ds);
    let (pi, qi) = if main_h { (0, 1) } else { (1, 0) };
    let raw: Vec<[i64; 2]> = if opposite(ds, de) {
        if dot(sub(e, s), ud) >= 0 {
            // Rule 1: aligned straight line, or a Z through the midpoint.
            if (e[qi] - s[qi]).abs() <= ALIGNED_TOLERANCE {
                vec![s, e]
            } else {
                let m = mid(s[pi], e[pi]);
                if main_h {
                    vec![s, [m, s[1]], [m, e[1]], e]
                } else {
                    vec![s, [s[0], m], [e[0], m], e]
                }
            }
        } else {
            // Rule 5: out, across a lane between the stub points, and in.
            let a = step(s, ds, stub);
            let b = step(e, de, stub);
            let lane = if a[qi] == b[qi] {
                s[qi] + stub
            } else {
                mid(a[qi], b[qi])
            };
            if main_h {
                vec![s, a, [a[0], lane], [b[0], lane], b, e]
            } else {
                vec![s, a, [lane, a[1]], [lane, b[1]], b, e]
            }
        }
    } else if ds == de {
        // Rule 2: a U past the farther end.
        let far = if ud[pi] > 0 {
            s[pi].max(e[pi])
        } else {
            s[pi].min(e[pi])
        } + ud[pi] * stub;
        if main_h {
            vec![s, [far, s[1]], [far, e[1]], e]
        } else {
            vec![s, [s[0], far], [e[0], far], e]
        }
    } else {
        // Perpendicular.
        let c = if main_h { [e[0], s[1]] } else { [s[0], e[1]] };
        if dot(sub(c, s), ud) >= 0 && dot(sub(c, e), unit(de)) >= 0 {
            vec![s, c, e]
        } else {
            let a = step(s, ds, stub);
            let b = step(e, de, stub);
            let k = if main_h { [a[0], b[1]] } else { [b[0], a[1]] };
            vec![s, a, k, b, e]
        }
    };
    simplify(&raw)
}

/// The cubic Bézier control points of a `curve` route (R5).
#[must_use]
pub fn curve(s: [i64; 2], ds: Side, e: [i64; 2], de: Side) -> [[i64; 2]; 4] {
    let d = rdiv(i128::from((e[0] - s[0]).abs() + (e[1] - s[1]).abs()), 4);
    [s, step(s, ds, d), step(e, de, d), e]
}

/// The point at parameter `t` (thousandths) of a cubic: exact integers, then one division.
#[must_use]
pub fn curve_point(c: &[[i64; 2]; 4], t: i64) -> [i64; 2] {
    let u = i128::from(1000 - t);
    let t = i128::from(t);
    let w = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
    let at = |axis: usize| {
        let num: i128 = c
            .iter()
            .zip(w)
            .map(|(p, w)| w * i128::from(p.get(axis).copied().unwrap_or(0)))
            .sum();
        rdiv(num, 1_000_000_000)
    };
    [at(0), at(1)]
}

/// An elbow route through waypoints (R4). Between consecutive points the route is one segment
/// when they share a coordinate; otherwise an L whose first segment is perpendicular to the
/// previous one (for the first leg: along the start direction `ds`).
#[must_use]
pub fn through(s: [i64; 2], ds: Side, via: &[[i64; 2]], e: [i64; 2]) -> Vec<[i64; 2]> {
    let mut out = vec![s];
    let mut prev_horizontal = horizontal(ds);
    let mut p = s;
    for q in via.iter().copied().chain(std::iter::once(e)) {
        if p == q {
            continue;
        }
        if p[0] == q[0] {
            out.push(q);
            prev_horizontal = false;
        } else if p[1] == q[1] {
            out.push(q);
            prev_horizontal = true;
        } else {
            // First segment along the previous axis for the first leg, perpendicular after it.
            let first_horizontal = if out.len() == 1 {
                horizontal(ds)
            } else {
                !prev_horizontal
            };
            let c = if first_horizontal {
                [q[0], p[1]]
            } else {
                [p[0], q[1]]
            };
            out.push(c);
            out.push(q);
            prev_horizontal = !first_horizontal;
        }
        p = q;
    }
    simplify(&out)
}
