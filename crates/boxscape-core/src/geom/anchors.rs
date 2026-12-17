//! Published anchors and `side@f` outline points per shape
//! (specs/002-geometry-resolution/contracts/anchors-and-spacing.md A1, A2).
//!
//! Everything here is integer arithmetic on thousandths of a diagram unit. A box is
//! `[x, y, w, h]`; a point is `[x, y]`.

// Geometry formulas follow the contract notation (`x0`, `w`, `a`, `b`, ...).
#![allow(clippy::many_single_char_names)]

use crate::geom::num::{CYLINDER_CAP_DIV, INV_SQRT2, round_sqrt};
use crate::model::connector::Side;
use crate::model::element::Shape;

const RECT_NAMES: [&str; 9] = [
    "top",
    "right",
    "bottom",
    "left",
    "top-left",
    "top-right",
    "bottom-left",
    "bottom-right",
    "center",
];
const ELLIPSE_NAMES: [&str; 13] = [
    "top", "right", "bottom", "left", "ne", "se", "sw", "nw", "center", "n", "e", "s", "w",
];
const DIAMOND_NAMES: [&str; 9] = [
    "top", "right", "bottom", "left", "ne", "se", "sw", "nw", "center",
];
const CYLINDER_NAMES: [&str; 11] = [
    "top",
    "right",
    "bottom",
    "left",
    "top-left",
    "top-right",
    "bottom-left",
    "bottom-right",
    "center",
    "top-center",
    "bottom-center",
];
const CYLINDER_HORIZONTAL_NAMES: [&str; 11] = [
    "top",
    "right",
    "bottom",
    "left",
    "top-left",
    "top-right",
    "bottom-left",
    "bottom-right",
    "center",
    "left-center",
    "right-center",
];

/// The name a horizontal cylinder's anchor has on the transposed (upright) cylinder, and the other
/// way round: transposing swaps x and y, so `top` and `left` trade places, as do `right` and `bottom`,
/// `top-right` and `bottom-left`, and the cap centers.
fn transposed_name(name: &str) -> &str {
    match name {
        "top" => "left",
        "left" => "top",
        "right" => "bottom",
        "bottom" => "right",
        "top-right" => "bottom-left",
        "bottom-left" => "top-right",
        "left-center" => "top-center",
        "right-center" => "bottom-center",
        other => other,
    }
}

const fn transposed_side(side: Side) -> Side {
    match side {
        Side::Top => Side::Left,
        Side::Left => Side::Top,
        Side::Right => Side::Bottom,
        Side::Bottom => Side::Right,
    }
}

const fn transposed_rect(r: [i64; 4]) -> [i64; 4] {
    [r[1], r[0], r[3], r[2]]
}

/// `round(a / d)`, halves away from zero; 0 when `d` is zero.
fn rdiv(a: i128, d: i128) -> i64 {
    if d == 0 {
        return 0;
    }
    let q = (2 * a.abs() + d.abs()) / (2 * d.abs());
    let q = if (a < 0) == (d < 0) { q } else { -q };
    i64::try_from(q).unwrap_or(if q < 0 { i64::MIN } else { i64::MAX })
}

fn half(v: i64) -> i64 {
    rdiv(i128::from(v), 2)
}

fn frac(v: i64, num: i64, den: i64) -> i64 {
    rdiv(i128::from(v) * i128::from(num), i128::from(den))
}

/// `round_sqrt(n, d)` as a signed value.
fn rsqrt(n: i128, d: i128) -> i64 {
    let (Ok(n), Ok(d)) = (u128::try_from(n.max(0)), u128::try_from(d.max(0))) else {
        return 0;
    };
    i64::try_from(round_sqrt(n, d)).unwrap_or(i64::MAX)
}

/// The names of the anchors a shape publishes, in documentation order.
#[must_use]
pub const fn anchor_names(shape: Shape) -> &'static [&'static str] {
    match shape {
        Shape::Rectangle | Shape::Rounded => &RECT_NAMES,
        Shape::Ellipse => &ELLIPSE_NAMES,
        Shape::Diamond => &DIAMOND_NAMES,
        Shape::Cylinder => &CYLINDER_NAMES,
        Shape::CylinderHorizontal => &CYLINDER_HORIZONTAL_NAMES,
    }
}

/// The cylinder cap half-height: `round(min(w, h) / 6)`, at most `h / 2`.
fn cap(r: [i64; 4]) -> i64 {
    cylinder_cap(r[2], r[3])
}

/// The cap half-size of a `w` by `h` cylinder, upright or lying: `round(min(w, h) / 6)`, at most half
/// of the smaller side (contracts/cylinders.md C1).
#[must_use]
pub fn cylinder_cap(w: i64, h: i64) -> i64 {
    rdiv(i128::from(w.min(h)), i128::from(CYLINDER_CAP_DIV)).min(half(w.min(h)))
}

/// The anchor `name` of a box of the given shape, or `None` when the shape does not publish it.
///
/// `radius` is the corner radius of a `rounded` shape (clamped to half the short side).
#[must_use]
pub fn anchor(shape: Shape, r: [i64; 4], radius: i64, name: &str) -> Option<[i64; 2]> {
    if !anchor_names(shape).contains(&name) {
        return None;
    }
    if shape == Shape::CylinderHorizontal {
        // The upright cylinder on the transposed box, with x and y swapped back.
        return anchor(
            Shape::Cylinder,
            transposed_rect(r),
            radius,
            transposed_name(name),
        )
        .map(|p| [p[1], p[0]]);
    }
    let [x0, y0, w, h] = r;
    let (x1, y1) = (x0 + w, y0 + h);
    let (cx, cy) = (x0 + half(w), y0 + half(h));
    let name = match (shape, name) {
        (Shape::Ellipse, "n") => "top",
        (Shape::Ellipse, "e") => "right",
        (Shape::Ellipse, "s") => "bottom",
        (Shape::Ellipse, "w") => "left",
        _ => name,
    };
    let corner = |sx: bool, sy: bool| -> [i64; 2] {
        let k = radius.clamp(0, half(w.min(h)));
        let inset = if shape == Shape::Rounded {
            k - frac(k, INV_SQRT2, 1_000_000)
        } else {
            0
        };
        [
            if sx { x1 - inset } else { x0 + inset },
            if sy { y1 - inset } else { y0 + inset },
        ]
    };
    let diag = |sx: bool, sy: bool| -> [i64; 2] {
        if shape == Shape::Diamond {
            [
                half(if sx { x1 + cx } else { x0 + cx }),
                half(if sy { y1 + cy } else { y0 + cy }),
            ]
        } else {
            let dx = frac(half(w), INV_SQRT2, 1_000_000);
            let dy = frac(half(h), INV_SQRT2, 1_000_000);
            [
                if sx { cx + dx } else { cx - dx },
                if sy { cy + dy } else { cy - dy },
            ]
        }
    };
    Some(match name {
        "top" => [cx, y0],
        "right" => [x1, cy],
        "bottom" => [cx, y1],
        "left" => [x0, cy],
        "center" => [cx, cy],
        "top-left" => corner(false, false),
        "top-right" => corner(true, false),
        "bottom-left" => corner(false, true),
        "bottom-right" => corner(true, true),
        "ne" => diag(true, false),
        "se" => diag(true, true),
        "sw" => diag(false, true),
        "nw" => diag(false, false),
        "top-center" => [cx, y0 + cap(r)],
        "bottom-center" => [cx, y1 - cap(r)],
        _ => return None,
    })
}

/// The outline point of `side@f`, with `f` in thousandths of the side length (0 to 1000).
///
/// `top` and `bottom` run left to right, `left` and `right` top to bottom.
#[must_use]
pub fn side_point(shape: Shape, r: [i64; 4], radius: i64, side: Side, f: i64) -> [i64; 2] {
    if shape == Shape::CylinderHorizontal {
        let p = side_point(
            Shape::Cylinder,
            transposed_rect(r),
            radius,
            transposed_side(side),
            f,
        );
        return [p[1], p[0]];
    }
    let [x0, y0, w, h] = r;
    let (x1, y1) = (x0 + w, y0 + h);
    let (cx, cy) = (x0 + half(w), y0 + half(h));
    let horizontal = matches!(side, Side::Top | Side::Bottom);
    let len = if horizontal { w } else { h };
    let t = frac(len, f, 1000);
    let (a, b) = (i128::from(half(w)), i128::from(half(h)));
    let at = |x: i64, y: i64| [x, y];
    match shape {
        Shape::Rectangle => match side {
            Side::Top => at(x0 + t, y0),
            Side::Bottom => at(x0 + t, y1),
            Side::Left => at(x0, y0 + t),
            Side::Right => at(x1, y0 + t),
        },
        Shape::Rounded => {
            let k = radius.clamp(0, half(w.min(h)));
            let along = |len: i64| t.clamp(k, (len - k).max(k));
            match side {
                Side::Top => at(x0 + along(w), y0),
                Side::Bottom => at(x0 + along(w), y1),
                Side::Left => at(x0, y0 + along(h)),
                Side::Right => at(x1, y0 + along(h)),
            }
        }
        Shape::Ellipse => {
            if horizontal {
                let dx = i128::from(x0 + t - cx);
                let d = rsqrt(b * b * (a * a - dx * dx).max(0), a * a);
                at(x0 + t, if side == Side::Top { cy - d } else { cy + d })
            } else {
                let dy = i128::from(y0 + t - cy);
                let d = rsqrt(a * a * (b * b - dy * dy).max(0), b * b);
                at(if side == Side::Left { cx - d } else { cx + d }, y0 + t)
            }
        }
        Shape::Diamond => {
            if horizontal {
                let x = x0 + t;
                let run = if x <= cx { x - x0 } else { x1 - x };
                let d = frac(run, h, w);
                at(x, if side == Side::Top { cy - d } else { cy + d })
            } else {
                let y = y0 + t;
                let run = if y <= cy { y - y0 } else { y1 - y };
                let d = frac(run, w, h);
                at(if side == Side::Left { cx - d } else { cx + d }, y)
            }
        }
        Shape::Cylinder | Shape::CylinderHorizontal => {
            // (the horizontal variant returned above)
            let ry = cap(r);
            if horizontal {
                let dx = i128::from(x0 + t - cx);
                let ry128 = i128::from(ry);
                let d = rsqrt(ry128 * ry128 * (a * a - dx * dx).max(0), a * a);
                if side == Side::Top {
                    at(x0 + t, y0 + ry - d)
                } else {
                    at(x0 + t, y1 - ry + d)
                }
            } else {
                let y = y0 + t.clamp(ry, (h - ry).max(ry));
                at(if side == Side::Left { x0 } else { x1 }, y)
            }
        }
    }
}
