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
