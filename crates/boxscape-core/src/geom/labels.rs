//! Connector label placement (specs/002-geometry-resolution/contracts/routes-and-jumps.md L1).
//!
//! Pure integer geometry: the point at a fraction of a path's length, and the box that sits on it.

// INVARIANT: points are `[i64; 2]`, so the constant axis indices below cannot panic.
#![allow(clippy::indexing_slicing)]

use crate::geom::num::round_sqrt;
use crate::model::connector::LabelAlign;

/// `round(a / d)`, halves away from zero; 0 when `d` is zero.
fn rdiv(a: i128, d: i128) -> i64 {
    if d == 0 {
        return 0;
    }
    let q = (2 * a.abs() + d.abs()) / (2 * d.abs());
    let q = if (a < 0) == (d < 0) { q } else { -q };
    i64::try_from(q).unwrap_or(if q < 0 { i64::MIN } else { i64::MAX })
}

/// The length of one segment: exact for horizontal and vertical ones, a rounded square root
/// (P-sqrt) for diagonals.
#[must_use]
pub fn length(a: [i64; 2], b: [i64; 2]) -> i64 {
    let (dx, dy) = (i128::from(b[0] - a[0]), i128::from(b[1] - a[1]));
    if dx == 0 || dy == 0 {
        return i64::try_from(dx.abs() + dy.abs()).unwrap_or(i64::MAX);
    }
    let n = u128::try_from(dx * dx + dy * dy).unwrap_or(0);
    i64::try_from(round_sqrt(n, 1)).unwrap_or(i64::MAX)
}

/// The point at `f` thousandths of the path length (P-frac for the distance).
#[must_use]
pub fn point_along(points: &[[i64; 2]], f: i64) -> [i64; 2] {
    let Some(first) = points.first().copied() else {
        return [0, 0];
    };
    let lens: Vec<i64> = points.windows(2).map(|w| length(w[0], w[1])).collect();
    let total: i64 = lens.iter().sum();
    let target = rdiv(i128::from(total) * i128::from(f), 1000);
    let mut done = 0;
    for (w, len) in points.windows(2).zip(&lens) {
        if target <= done + len && *len > 0 {
            let rem = i128::from(target - done);
            let l = i128::from(*len);
            return [
                w[0][0] + rdiv(i128::from(w[1][0] - w[0][0]) * rem, l),
                w[0][1] + rdiv(i128::from(w[1][1] - w[0][1]) * rem, l),
            ];
        }
        done += len;
    }
    points.last().copied().unwrap_or(first)
}

/// The label box `[x, y, w, h]` for a text block of `size` placed on `at` plus `offset`:
/// centered on the point, or with its left (`start`) or right (`end`) edge midpoint on it.
#[must_use]
pub fn place(at: [i64; 2], offset: [i64; 2], size: [i64; 2], align: LabelAlign) -> [i64; 4] {
    let (px, py) = (at[0] + offset[0], at[1] + offset[1]);
    let y = py - rdiv(i128::from(size[1]), 2);
    let x = match align {
        LabelAlign::Start => px,
        LabelAlign::Center => px - rdiv(i128::from(size[0]), 2),
        LabelAlign::End => px - size[0],
    };
    [x, y, size[0], size[1]]
}
