//! Independent geometry oracle, written from `specs/002-geometry-resolution/contracts/` only
//! (numerics-and-text N1-N3, anchors-and-spacing A4). It uses plain `i128` thousandths arithmetic and
//! does not call anything in `boxscape_core::geom`.
#![allow(dead_code)]

/// Round-half-away-from-zero of `num / den` (`den > 0`), P-rounding.
pub fn round_div(num: i128, den: i128) -> i128 {
    let (n, d) = (num.abs(), den);
    let q = (2 * n + d) / (2 * d);
    if num < 0 { -q } else { q }
}

/// P-frac: `round(length * f / 1000)`.
pub fn frac(length: i128, f: i128) -> i128 {
    round_div(length * f, 1000)
}

/// A4 steps 4-5: positions (fractions in thousandths) of `n` ends on a side with no explicit ends.
/// One interval `[0, 1000]` holds all `n` ends: end `i` sits at `round(1000 * i / (n + 1))`.
pub fn even_fractions(n: i128) -> Vec<i128> {
    (1..=n).map(|i| round_div(1000 * i, n + 1)).collect()
}

/// N3: floor of the square root of an integer, by bisection.
pub fn isqrt(v: i128) -> i128 {
    let (mut lo, mut hi) = (0_i128, v.max(1) + 1);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if mid * mid <= v {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// R5: the two control points of a `curve` route, in thousandths. `ds` and `de` are unit direction
/// vectors (the outward normals of the start and end sides).
pub fn curve_controls(
    s: [i128; 2],
    e: [i128; 2],
    ds: [i128; 2],
    de: [i128; 2],
) -> ([i128; 2], [i128; 2]) {
    let d = round_div((e[0] - s[0]).abs() + (e[1] - s[1]).abs(), 4);
    (
        [s[0] + ds[0] * d, s[1] + ds[1] * d],
        [e[0] + de[0] * d, e[1] + de[1] * d],
    )
}

/// R5: the point at parameter `t` (thousandths) of a cubic Bezier, with one final rounding.
pub fn curve_point(p: [[i128; 2]; 4], t: i128) -> [i128; 2] {
    let u = 1000 - t;
    let w = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t];
    let at = |k: usize| round_div((0..4).map(|i| w[i] * p[i][k]).sum::<i128>(), 1_000_000_000);
    [at(0), at(1)]
}

/// One primitive of a marker outline, in thousandths of a diagram unit.
#[derive(Debug, PartialEq, Eq)]
pub enum Prim {
    Polygon(Vec<[i128; 2]>, bool),
    Polyline(Vec<[i128; 2]>),
    Circle([i128; 2], i128, bool),
}

/// M2 catalogue rows: `(parts in marker space, base)`; polygons and circles carry `filled`.
fn catalogue(name: &str) -> Option<(Vec<Prim>, [i128; 2])> {
    let arrow = vec![[0, 0], [-1000, -500], [-1000, 500]];
    let diamond = vec![[0, 0], [-500, -500], [-1000, 0], [-500, 500]];
    Some(match name {
        "arrow" | "soft" => (vec![Prim::Polygon(arrow, true)], [-1000, 0]),
        "arrow-open" => (vec![Prim::Polygon(arrow, false)], [-1000, 0]),
        "vee" => (
            vec![Prim::Polyline(vec![[-1000, -500], [0, 0], [-1000, 500]])],
            [0, 0],
        ),
        "stealth" => (
            vec![Prim::Polygon(
                vec![[0, 0], [-1000, -500], [-700, 0], [-1000, 500]],
                true,
            )],
            [-700, 0],
        ),
        "chevron" => (
            vec![Prim::Polyline(vec![[-600, -500], [0, 0], [-600, 500]])],
            [0, 0],
        ),
        "double-chevron" => (
            vec![
                Prim::Polyline(vec![[-1100, -500], [-500, 0], [-1100, 500]]),
                Prim::Polyline(vec![[-600, -500], [0, 0], [-600, 500]]),
            ],
            [0, 0],
        ),
        "dot" => (vec![Prim::Circle([-500, 0], 500, true)], [-1000, 0]),
        "circle" => (vec![Prim::Circle([-500, 0], 500, false)], [-1000, 0]),
        "square" => (
            vec![Prim::Polygon(
                vec![[-1000, -500], [0, -500], [0, 500], [-1000, 500]],
                true,
            )],
            [-1000, 0],
        ),
        "bar" => (
            vec![Prim::Polyline(vec![[-250, -500], [-250, 500]])],
            [-250, 0],
        ),
        "diamond" => (vec![Prim::Polygon(diamond, true)], [-1000, 0]),
        "diamond-open" => (vec![Prim::Polygon(diamond, false)], [-1000, 0]),
        _ => return None,
    })
}

fn rot(dir: &str, p: [i128; 2]) -> [i128; 2] {
    match dir {
        "down" => [-p[1], p[0]],
        "left" => [-p[0], -p[1]],
        "up" => [p[1], -p[0]],
        _ => p,
    }
}

/// M1: the outline of marker `name` at `tip` travelling in `dir` (`right|down|left|up`) at size `s`
/// (thousandths): each coordinate is scaled `round(c * s / 1000)`, rotated exactly, then translated.
pub fn marker_outline(
    name: &str,
    tip: [i128; 2],
    dir: &str,
    s: i128,
) -> Option<(Vec<Prim>, [i128; 2])> {
    let (parts, base) = catalogue(name)?;
    let place = |p: [i128; 2]| {
        let q = rot(dir, [round_div(p[0] * s, 1000), round_div(p[1] * s, 1000)]);
        [tip[0] + q[0], tip[1] + q[1]]
    };
    let out = parts
        .into_iter()
        .map(|p| match p {
            Prim::Polygon(v, f) => Prim::Polygon(v.into_iter().map(place).collect(), f),
            Prim::Polyline(v) => Prim::Polyline(v.into_iter().map(place).collect()),
            Prim::Circle(c, r, f) => Prim::Circle(place(c), round_div(r * s, 1000), f),
        })
        .collect();
    Some((out, place(base)))
}

/// One rounded bend by the oracle: vertex index, trim points, control point (all thousandths).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleCorner {
    pub bend: usize,
    pub from: [i128; 2],
    pub control: [i128; 2],
    pub to: [i128; 2],
}

fn seg_len(a: [i128; 2], b: [i128; 2]) -> i128 {
    (b[0] - a[0]).abs() + (b[1] - a[1]).abs()
}

fn axis_aligned(a: [i128; 2], b: [i128; 2]) -> bool {
    (a[0] == b[0]) != (a[1] == b[1])
}

fn sign(v: i128) -> i128 {
    v.signum()
}

/// connector-rounding.md algorithm, steps 1-5, written without reference to the implementation.
/// `hops` are `(segment, lo, hi)` in coordinates along the segment's axis.
pub fn oracle_corners(
    poly: &[[i128; 2]],
    hops: &[(usize, i128, i128)],
    radius: i128,
    start_clear: i128,
    end_clear: i128,
) -> Vec<OracleCorner> {
    let mut out = Vec::new();
    if radius <= 0 || poly.len() < 3 {
        return out;
    }
    let last_seg = poly.len() - 2;
    for v in 1..poly.len() - 1 {
        let (p, q, r) = (poly[v - 1], poly[v], poly[v + 1]);
        if !axis_aligned(p, q) || !axis_aligned(q, r) {
            continue;
        }
        let (lin, lout) = (seg_len(p, q), seg_len(q, r));
        let along = |a: [i128; 2], b: [i128; 2]| usize::from(a[0] == b[0]);
        // Distance from the vertex to the nearest hop edge on a segment (or the whole segment).
        let free = |seg: usize, len: i128, axis: usize| {
            let c = q[axis];
            hops.iter()
                .filter(|h| h.0 == seg)
                .map(|&(_, lo, hi)| {
                    if c >= hi {
                        c - hi
                    } else if c <= lo {
                        lo - c
                    } else {
                        0
                    }
                })
                .fold(len, i128::min)
        };
        let mut limit_in = lin / 2;
        let mut limit_out = lout / 2;
        if v - 1 == 0 {
            limit_in = limit_in.min((lin - start_clear).max(0));
        }
        if v == last_seg {
            limit_out = limit_out.min((lout - end_clear).max(0));
        }
        let d = radius
            .min(limit_in)
            .min(limit_out)
            .min(free(v - 1, lin, along(p, q)))
            .min(free(v, lout, along(q, r)));
        if d <= 0 {
            continue;
        }
        let (ux, uy) = (sign(q[0] - p[0]), sign(q[1] - p[1]));
        let (wx, wy) = (sign(r[0] - q[0]), sign(r[1] - q[1]));
        out.push(OracleCorner {
            bend: v,
            from: [q[0] - ux * d, q[1] - uy * d],
            control: q,
            to: [q[0] + wx * d, q[1] + wy * d],
        });
    }
    out
}

impl OracleCorner {
    /// Bernstein polynomial at t=1/2, scaled by four to retain exact integer coordinates.
    pub fn midpoint_times_four(&self, axis: usize) -> i128 {
        self.from[axis] + 2 * self.control[axis] + self.to[axis]
    }
}
