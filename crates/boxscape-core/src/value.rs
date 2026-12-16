//! Numbers, units, and value forms (contracts/value-forms.md).

use std::fmt;

use crate::diag::{Diagnostic, code};

/// Maximum magnitude of an authored number, in diagram units.
const MAX_MAGNITUDE: i64 = 10_000_000;

/// A length or number in thousandths of a diagram unit (no `NaN` or infinity exists).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Num(i64);

impl Num {
    /// From a raw count of thousandths.
    #[must_use]
    pub const fn from_thousandths(t: i64) -> Self {
        Self(t)
    }

    /// The raw count of thousandths.
    #[must_use]
    pub const fn thousandths(self) -> i64 {
        self.0
    }

    /// Parses `["-"] 1*DIGIT ["." 1*3DIGIT]` with the range and precision rules.
    ///
    /// # Errors
    /// `value.bad_form`, `number.precision`, or `number.range`.
    pub fn parse(s: &str) -> Result<Self, Diagnostic> {
        let bad = || {
            Diagnostic::error(code::VALUE_BAD_FORM, format!("'{s}' is not a number.")).with_hint(
                "Write a plain decimal such as 12 or -3.5 (no '+', exponent, or leading '.').",
            )
        };
        let (neg, rest) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
        let (int, frac) = rest.split_once('.').unwrap_or((rest, ""));
        let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        if int.is_empty()
            || !digits(int)
            || !digits(frac)
            || (rest.contains('.') && frac.is_empty())
        {
            return Err(bad());
        }
        if frac.len() > 3 {
            return Err(Diagnostic::error(
                code::NUMBER_PRECISION,
                format!("'{s}' has more than 3 decimal places."),
            )
            .with_hint("Round to at most 3 decimals."));
        }
        let range = || {
            Diagnostic::error(
                code::NUMBER_RANGE,
                format!("'{s}' is outside +/-{MAX_MAGNITUDE}."),
            )
            .with_hint("Use a magnitude of at most 10000000 diagram units.")
        };
        let int_v: i64 = int.parse().map_err(|_| range())?;
        if int_v > MAX_MAGNITUDE {
            return Err(range());
        }
        let mut frac_v: i64 = frac.parse().unwrap_or(0);
        for _ in frac.len()..3 {
            frac_v *= 10;
        }
        let total = int_v * 1000 + frac_v;
        if total > MAX_MAGNITUDE * 1000 {
            return Err(range());
        }
        Ok(Self(if neg { -total } else { total }))
    }

    /// `self * p / 100`, where `p` is a percentage in thousandths (`"12.5%"` is `12_500`),
    /// rounded half away from zero at this operation.
    #[must_use]
    pub fn percent(self, p: Self) -> Self {
        Self(div_round(i128::from(self.0) * i128::from(p.0), 100_000))
    }
}

/// Integer division rounding half away from zero.
fn div_round(n: i128, d: i128) -> i64 {
    let q = (2 * n.abs() + d) / (2 * d);
    let q = if n < 0 { -q } else { q };
    i64::try_from(q).unwrap_or(if q < 0 { i64::MIN } else { i64::MAX })
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let (int, frac) = (abs / 1000, abs % 1000);
        if frac == 0 {
            write!(f, "{sign}{int}")
        } else {
            let frac = format!("{frac:03}");
            write!(f, "{sign}{int}.{}", frac.trim_end_matches('0'))
        }
    }
}

#[cfg(test)]
mod num_tests {
    use super::*;

    #[test]
    fn parses_and_formats_shortest() {
        for (s, thousandths, out) in [
            ("0", 0, "0"),
            ("-0", 0, "0"),
            ("12", 12_000, "12"),
            ("12.5", 12_500, "12.5"),
            ("12.500", 12_500, "12.5"),
            ("-0.001", -1, "-0.001"),
            ("0.125", 125, "0.125"),
            ("10000000", 10_000_000_000, "10000000"),
        ] {
            let n = Num::parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"));
            assert_eq!(n.thousandths(), thousandths, "{s}");
            assert_eq!(n.to_string(), out, "{s}");
        }
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert_eq!(Num::parse("1.2345").unwrap_err().code, "number.precision");
    }

    #[test]
    fn rejects_out_of_range() {
        assert_eq!(Num::parse("10000000.001").unwrap_err().code, "number.range");
        assert_eq!(Num::parse("-10000001").unwrap_err().code, "number.range");
    }

    #[test]
    fn rejects_non_numbers() {
        for bad in [
            "", "+1", "1e3", ".5", "5.", "0x1F", "1,5", "--1", "NaN", "inf", " 1",
        ] {
            assert_eq!(Num::parse(bad).unwrap_err().code, "value.bad_form", "{bad}");
        }
    }

    #[test]
    fn rounds_half_away_from_zero() {
        // 10% of 0.005 = 0.0005 -> 0.001 half away
        assert_eq!(
            Num::from_thousandths(5)
                .percent(Num::from_thousandths(10_000))
                .thousandths(),
            1
        );
        assert_eq!(
            Num::from_thousandths(-5)
                .percent(Num::from_thousandths(10_000))
                .thousandths(),
            -1
        );
    }
}
