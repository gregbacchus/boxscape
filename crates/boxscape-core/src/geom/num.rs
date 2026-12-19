//! Fixed-point numerics for geometry resolution (contracts/numerics-and-text.md).
//!
//! Every length is a [`Num`] (thousandths of a diagram unit). Intermediate products use 128-bit
//! integers, every result is range-checked, and the only rounding is half away from zero at the
//! documented rounding points. No floating point and no platform maths library is used.

use crate::value::Num;

/// Largest permitted absolute value of any resolved length, in thousandths (1,000,000 units).
pub const RANGE_LIMIT: i64 = 1_000_000_000;
/// `1 / sqrt(2)` at scale 10⁶, equal to `round_sqrt(10¹², 2)`.
pub const INV_SQRT2: i64 = 707_107;
/// Default `line.height` multiplier (1.25), in thousandths.
pub const LINE_HEIGHT_DEFAULT: i64 = 1250;
/// Default `route.stub` length (16 units), in thousandths.
pub const ROUTE_STUB_DEFAULT: i64 = 16_000;
/// Default `jump.size` (6 units), in thousandths.
pub const JUMP_SIZE_DEFAULT: i64 = 6000;
/// Default `space.canvas` margin (16 units), in thousandths.
pub const CANVAS_MARGIN_DEFAULT: i64 = 16_000;
/// A cylinder's cap half-height is `min(w, h) / CYLINDER_CAP_DIV`.
pub const CYLINDER_CAP_DIV: i64 = 6;
/// Two coordinates within this many thousandths count as aligned.
pub const ALIGNED_TOLERANCE: i64 = 500;

/// One documented rounding point (contracts/numerics-and-text.md N2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundingPoint {
    /// Stable identifier such as `P-pct`.
    pub id: &'static str,
    /// Where the rounding happens.
    pub description: &'static str,
}

/// Every rounding point; rounding happens nowhere else.
pub const ROUNDING_POINTS: [RoundingPoint; 8] = [
    RoundingPoint {
        id: "P-pct",
        description: "after each percent multiplication: round(a × p / 100)",
    },
    RoundingPoint {
        id: "P-div",
        description: "after each division by an integer: round(a / n)",
    },
    RoundingPoint {
        id: "P-mid",
        description: "midpoints: round((a + b) / 2)",
    },
    RoundingPoint {
        id: "P-frac",
        description: "each fraction applied to a length: round(length × f / 1000), f in thousandths",
    },
    RoundingPoint {
        id: "P-text",
        description: "once per text box width and height",
    },
    RoundingPoint {
        id: "P-spacing",
        description: "each spaced position along a side: round(interval length × i / (m + 1))",
    },
    RoundingPoint {
        id: "P-scale",
        description: "each marker coordinate: round(coordinate × s / 1000)",
    },
    RoundingPoint {
        id: "P-sqrt",
        description: "each square root: nearest integer, halves up",
    },
];

/// A length or intermediate result left the permitted range (`resolve.overflow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a length is outside the permitted range of ±{RANGE_LIMIT} thousandths")]
pub struct Overflow;

/// Checks that `v` lies within [`RANGE_LIMIT`] and returns it as a [`Num`].
///
/// # Errors
/// [`Overflow`] when the absolute value exceeds the limit.
pub fn check(v: i128) -> Result<Num, Overflow> {
    if v.unsigned_abs() > u128::from(RANGE_LIMIT.unsigned_abs()) {
        return Err(Overflow);
    }
    i64::try_from(v)
        .map(Num::from_thousandths)
        .map_err(|_| Overflow)
}

fn wide(n: Num) -> i128 {
    i128::from(n.thousandths())
}

/// `a + b`, range-checked.
///
/// # Errors
/// [`Overflow`] when the sum leaves the range.
pub fn add(a: Num, b: Num) -> Result<Num, Overflow> {
    check(wide(a) + wide(b))
}

/// `a - b`, range-checked.
///
/// # Errors
/// [`Overflow`] when the difference leaves the range.
pub fn sub(a: Num, b: Num) -> Result<Num, Overflow> {
    check(wide(a) - wide(b))
}

/// Integer division rounding half away from zero; `None` when `d` is zero.
pub(super) fn round_div(n: i128, d: i128) -> Option<i128> {
    if d == 0 {
        return None;
    }
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    let q = (2 * n.unsigned_abs() + d.unsigned_abs()) / (2 * d.unsigned_abs());
    let q = i128::try_from(q).ok()?;
    Some(if n < 0 { -q } else { q })
}

/// `round(a / n)` (rounding point P-div).
///
/// # Errors
/// [`Overflow`] when `n` is zero or the result leaves the range.
pub fn div_round(a: Num, n: i64) -> Result<Num, Overflow> {
    check(round_div(wide(a), i128::from(n)).ok_or(Overflow)?)
}

/// `round((a + b) / 2)` (rounding point P-mid).
///
/// # Errors
/// [`Overflow`] when an operand or the result leaves the range.
pub fn mid(a: Num, b: Num) -> Result<Num, Overflow> {
    check(round_div(wide(a) + wide(b), 2).ok_or(Overflow)?)
}

/// `round(a × m / d)` with one rounding (rounding point P-frac with `d = 1000`).
///
/// # Errors
/// [`Overflow`] when `d` is zero or the result leaves the range.
pub fn mul_div_round(a: Num, m: i64, d: i64) -> Result<Num, Overflow> {
    check(round_div(wide(a) * i128::from(m), i128::from(d)).ok_or(Overflow)?)
}

/// `round(a × p / 100)`, with `p` a percentage in thousandths of a percent (rounding point P-pct).
///
/// # Errors
/// [`Overflow`] when the result leaves the range.
pub fn percent(a: Num, p: Num) -> Result<Num, Overflow> {
    mul_div_round(a, p.thousandths(), 100_000)
}

/// The largest `r` with `r² ≤ x`, by integer arithmetic only.
#[must_use]
pub fn isqrt(x: u128) -> u128 {
    let mut num = x;
    let mut res: u128 = 0;
    let mut bit: u128 = 1 << 126;
    while bit > num {
        bit >>= 2;
    }
    while bit != 0 {
        if num >= res + bit {
            num -= res + bit;
            res = (res >> 1) + bit;
        } else {
            res >>= 1;
        }
        bit >>= 2;
    }
    res
}

/// `sqrt(n / d)` rounded to the nearest integer, halves up (rounding point P-sqrt).
///
/// Returns 0 when `d` is zero. Callers keep operands within the range of [`RANGE_LIMIT`], so the
/// intermediate products below fit in 128 bits; an unrepresentable product is treated as
/// "too large".
#[must_use]
pub fn round_sqrt(n: u128, d: u128) -> u128 {
    if d == 0 {
        return 0;
    }
    let r = isqrt(n / d);
    let up = r
        .checked_mul(2)
        .and_then(|v| v.checked_add(1))
        .and_then(|v| v.checked_mul(v))
        .and_then(|v| v.checked_mul(d))
        .zip(n.checked_mul(4))
        .is_some_and(|(lhs, rhs)| lhs <= rhs);
    if up { r + 1 } else { r }
}
