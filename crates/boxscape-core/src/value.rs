//! Numbers, units, and value forms (contracts/value-forms.md).

use std::fmt;

use schemars::JsonSchema;
use serde::{Serialize, Serializer};

use crate::diag::{Diagnostic, code};
use crate::model::Id;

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

impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.0 % 1000 == 0 {
            s.serialize_i64(self.0 / 1000)
        } else {
            // INVARIANT: |thousandths| <= 1e10 < 2^53, so the conversion to f64 is exact.
            #[allow(clippy::cast_precision_loss)]
            s.serialize_f64(self.0 as f64 / 1000.0)
        }
    }
}

impl JsonSchema for Num {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Num".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "type": "number",
            "minimum": -10_000_000,
            "maximum": 10_000_000,
            "multipleOf": 0.001
        })
    }
}

/// A reference to an element, a part of it, and optionally a fraction: `id[.part...][@fraction]`.
///
/// The same grammar serves value references (`web.right`) and connector attachments (`web.top@0.3`);
/// what each `part` means (slot, row, anchor) is decided by validation, not by the grammar.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ref {
    /// The element id.
    pub id: Id,
    /// Dotted parts after the id (slot, `rows`, row id, anchor name, ...).
    pub parts: Vec<String>,
    /// The `@` suffix: a fraction `0..1`, or an angle for `ellipse@deg`.
    pub fraction: Option<Num>,
}

fn bad_form(text: &str, what: &str, hint: &str) -> Diagnostic {
    Diagnostic::error(
        code::VALUE_BAD_FORM,
        format!("'{text}' is not a valid {what}."),
    )
    .with_hint(hint)
}

fn is_part_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

impl Ref {
    /// Parses `id[.part...][@fraction]`.
    ///
    /// # Errors
    /// `id.invalid`, `value.bad_form`, `number.*`.
    pub fn parse(text: &str) -> Result<Self, Diagnostic> {
        let hint = "Write a reference as id, id.anchor, or id.anchor@fraction, for example web.right or web.top@0.3.";
        let (path, fraction) = match text.split_once('@') {
            Some((p, f)) => {
                let n = Num::parse(f).map_err(|d| {
                    if d.code == code::VALUE_BAD_FORM {
                        bad_form(text, "reference", hint)
                    } else {
                        d
                    }
                })?;
                (p, Some(n))
            }
            None => (text, None),
        };
        let mut it = path.split('.');
        let first = it.next().unwrap_or("");
        if first.is_empty() {
            return Err(bad_form(text, "reference", hint));
        }
        let id = Id::parse(first)?;
        let mut parts = Vec::new();
        for p in it {
            if p.is_empty() || !p.chars().all(is_part_char) {
                return Err(bad_form(text, "reference", hint));
            }
            parts.push(p.to_string());
        }
        Ok(Self {
            id,
            parts,
            fraction,
        })
    }
}

impl fmt::Display for Ref {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id)?;
        for p in &self.parts {
            write!(f, ".{p}")?;
        }
        if let Some(n) = self.fraction {
            write!(f, "@{n}")?;
        }
        Ok(())
    }
}

/// The amount in an offset: a number or a `$token`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Amount {
    /// A non-negative number of diagram units.
    Fixed(Num),
    /// A token name (without the `$`).
    Token(String),
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(n) => write!(f, "{n}"),
            Self::Token(t) => write!(f, "${t}"),
        }
    }
}

/// `+ amount` or `- amount` after a reference.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Offset {
    /// True for `-`.
    pub negative: bool,
    /// The amount.
    pub amount: Amount,
}

/// Which end of a connector an end-relative value measures from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum End {
    /// `start`
    Start,
    /// `end`
    End,
}

/// Size keywords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Keyword {
    /// Size to content.
    Fit,
    /// Fill the available space.
    Fill,
    /// Let the layout decide.
    Auto,
}

impl Keyword {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "fit" => Some(Self::Fit),
            "fill" => Some(Self::Fill),
            "auto" => Some(Self::Auto),
            _ => None,
        }
    }

    /// The keyword text.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fit => "fit",
            Self::Fill => "fill",
            Self::Auto => "auto",
        }
    }
}

/// Which value forms a property accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueCtx {
    /// Accept `start +/- N` and `end +/- N` (connector coordinates only).
    pub endrel: bool,
    /// Accept `fit`, `fill`, `auto` (sizes only).
    pub keywords: bool,
}

impl ValueCtx {
    /// Element positions, margins, and gaps.
    #[must_use]
    pub const fn element_position() -> Self {
        Self {
            endrel: false,
            keywords: false,
        }
    }

    /// Element sizes.
    #[must_use]
    pub const fn size() -> Self {
        Self {
            endrel: false,
            keywords: true,
        }
    }

    /// Connector waypoints, segments, and label offsets.
    #[must_use]
    pub const fn connector() -> Self {
        Self {
            endrel: true,
            keywords: false,
        }
    }
}

/// A position or size value form (contracts/value-forms.md).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// A fixed number of diagram units.
    Fixed(Num),
    /// A percentage of the reference span (thousandths of a percent).
    Percent(Num),
    /// An element edge or anchor, with an optional single offset.
    Relative {
        /// The referenced edge or anchor.
        target: Ref,
        /// The optional offset.
        offset: Option<Offset>,
    },
    /// Distance from a connector end along the segment direction.
    EndRelative {
        /// The end measured from.
        end: End,
        /// True for `-`.
        negative: bool,
        /// The distance.
        amount: Amount,
    },
    /// A size keyword.
    Keyword(Keyword),
    /// A bare `$token` length.
    Token(String),
}

fn token_name(s: &str) -> Option<&str> {
    let name = s.strip_prefix('$')?;
    (!name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_')))
    .then_some(name)
}

fn parse_amount(text: &str, whole: &str) -> Result<Amount, Diagnostic> {
    if let Some(t) = token_name(text) {
        return Ok(Amount::Token(t.to_string()));
    }
    if text.starts_with('-') {
        return Err(bad_form(
            whole,
            "value",
            "Use '+' or '-' with a non-negative amount, not a negative number.",
        ));
    }
    Num::parse(text).map(Amount::Fixed).map_err(|d| {
        if d.code == code::VALUE_BAD_FORM {
            bad_form(
                whole,
                "value",
                "After '+' or '-' write a number or a $token.",
            )
        } else {
            d
        }
    })
}

impl Value {
    /// Parses a value form from scalar text. Context decides which forms are allowed.
    ///
    /// # Errors
    /// `value.bad_form`, `number.precision`, `number.range`, `id.invalid`.
    pub fn parse(text: &str, ctx: &ValueCtx) -> Result<Self, Diagnostic> {
        let hint = "Use a number (120), a percentage (\"50%\"), a reference with one offset (\"web.right + 16\"), or a size keyword.";
        if text.is_empty() || text != text.trim() {
            return Err(bad_form(text, "value", hint));
        }
        if let Some(k) = Keyword::parse(text) {
            return if ctx.keywords {
                Ok(Self::Keyword(k))
            } else {
                Err(bad_form(
                    text,
                    "value",
                    "Keywords such as fit, fill, and auto are only allowed for sizes.",
                ))
            };
        }
        if token_name(text).is_some() {
            return Ok(Self::Token(text.trim_start_matches('$').to_string()));
        }
        if text.contains('$') && !text.contains(" + ") && !text.contains(" - ") {
            return Err(bad_form(
                text,
                "value",
                "Write a token as $name, for example $space-4.",
            ));
        }
        if let Some(num) = text.strip_suffix('%') {
            return Num::parse(num).map(Self::Percent).map_err(|d| {
                if d.code == code::VALUE_BAD_FORM {
                    bad_form(text, "percentage", hint)
                } else {
                    d
                }
            });
        }
        let plus = text.find(" + ");
        let minus = text.find(" - ");
        let split = match (plus, minus) {
            (Some(p), Some(m)) => Some(if p < m { (p, false) } else { (m, true) }),
            (Some(p), None) => Some((p, false)),
            (None, Some(m)) => Some((m, true)),
            (None, None) => None,
        };
        if let Some((at, negative)) = split {
            let lhs = text.get(..at).unwrap_or("");
            let rhs = text.get(at + 3..).unwrap_or("");
            let amount = parse_amount(rhs, text)?;
            if ctx.endrel && (lhs == "start" || lhs == "end") {
                let end = if lhs == "start" { End::Start } else { End::End };
                return Ok(Self::EndRelative {
                    end,
                    negative,
                    amount,
                });
            }
            let target = Ref::parse(lhs).map_err(|_| bad_form(text, "value", hint))?;
            return Ok(Self::Relative {
                target,
                offset: Some(Offset { negative, amount }),
            });
        }
        if text.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.') {
            return match Num::parse(text) {
                Ok(n) => Ok(Self::Fixed(n)),
                Err(d) if d.code != code::VALUE_BAD_FORM => Err(d),
                Err(_) => Err(bad_form(text, "value", hint)),
            };
        }
        let target = Ref::parse(text).map_err(|d| {
            if d.code == code::ID_INVALID {
                d
            } else {
                bad_form(text, "value", hint)
            }
        })?;
        Ok(Self::Relative {
            target,
            offset: None,
        })
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(n) => write!(f, "{n}"),
            Self::Percent(n) => write!(f, "{n}%"),
            Self::Relative { target, offset } => {
                write!(f, "{target}")?;
                if let Some(o) = offset {
                    write!(f, " {} {}", if o.negative { '-' } else { '+' }, o.amount)?;
                }
                Ok(())
            }
            Self::EndRelative {
                end,
                negative,
                amount,
            } => {
                let e = if matches!(end, End::Start) {
                    "start"
                } else {
                    "end"
                };
                write!(f, "{e} {} {amount}", if *negative { '-' } else { '+' })
            }
            Self::Keyword(k) => f.write_str(k.as_str()),
            Self::Token(t) => write!(f, "${t}"),
        }
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(n) => n.serialize(s),
            other => s.serialize_str(&other.to_string()),
        }
    }
}

impl JsonSchema for Value {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Value".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "A fixed number, or a string: \"N%\", \"ref.anchor + 16\", \"start + 20\", fit, fill, auto, or $token.",
            "oneOf": [
                { "type": "number", "minimum": -10_000_000, "maximum": 10_000_000, "multipleOf": 0.001 },
                { "type": "string" }
            ]
        })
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

#[cfg(test)]
mod value_tests {
    use super::*;

    fn ctx() -> ValueCtx {
        ValueCtx::element_position()
    }

    #[test]
    fn parses_every_form() {
        let c = ValueCtx::connector();
        assert_eq!(
            Value::parse("120", &c).unwrap(),
            Value::Fixed(Num::from_thousandths(120_000))
        );
        assert_eq!(
            Value::parse("-3.5", &c).unwrap(),
            Value::Fixed(Num::from_thousandths(-3_500))
        );
        assert_eq!(
            Value::parse("50%", &c).unwrap(),
            Value::Percent(Num::from_thousandths(50_000))
        );
        assert_eq!(
            Value::parse("12.5%", &c).unwrap(),
            Value::Percent(Num::from_thousandths(12_500))
        );
        let rel = Value::parse("web.right + 16", &c).unwrap();
        assert!(
            matches!(rel, Value::Relative { ref target, offset: Some(Offset { negative: false, .. }) } if target.id.as_str() == "web" && target.parts == ["right"])
        );
        assert!(matches!(
            Value::parse("web-1.top@0.5 - 4", &c).unwrap(),
            Value::Relative {
                offset: Some(Offset { negative: true, .. }),
                ..
            }
        ));
        assert!(matches!(
            Value::parse("web.right", &c).unwrap(),
            Value::Relative { offset: None, .. }
        ));
        assert!(matches!(
            Value::parse("start + 20", &c).unwrap(),
            Value::EndRelative {
                end: End::Start,
                negative: false,
                ..
            }
        ));
        assert!(matches!(
            Value::parse("end - 20", &c).unwrap(),
            Value::EndRelative {
                end: End::End,
                negative: true,
                ..
            }
        ));
        assert_eq!(
            Value::parse("fit", &ValueCtx::size()).unwrap(),
            Value::Keyword(Keyword::Fit)
        );
        assert_eq!(
            Value::parse("fill", &ValueCtx::size()).unwrap(),
            Value::Keyword(Keyword::Fill)
        );
        assert_eq!(
            Value::parse("auto", &ValueCtx::size()).unwrap(),
            Value::Keyword(Keyword::Auto)
        );
        assert!(
            matches!(Value::parse("$space-4", &c).unwrap(), Value::Token(ref t) if t == "space-4")
        );
        assert!(
            matches!(Value::parse("web.right + $space-4", &c).unwrap(), Value::Relative { offset: Some(Offset { amount: Amount::Token(ref t), .. }), .. } if t == "space-4")
        );
    }

    #[test]
    fn canonical_text_round_trips() {
        let c = ValueCtx::connector();
        for s in [
            "120",
            "-3.5",
            "50%",
            "12.5%",
            "web.right + 16",
            "web-1.top@0.5 - 4",
            "web.right",
            "start + 20",
            "end - 20.5",
            "$space-4",
            "web.right + $space-4",
        ] {
            let v = Value::parse(s, &c).unwrap();
            assert_eq!(v.to_string(), s, "{s}");
            assert_eq!(Value::parse(&v.to_string(), &c).unwrap(), v);
        }
    }

    #[test]
    fn sign_needs_surrounding_spaces() {
        for bad in [
            "web.right+16",
            "web.right +16",
            "web.right+ 16",
            "web.right  +  16",
            "web.right + ",
            "web.right * 2",
            "web.right + 1 + 2",
        ] {
            let e = Value::parse(bad, &ctx()).expect_err(bad);
            assert_eq!(e.code, "value.bad_form", "{bad}");
        }
    }

    #[test]
    fn context_restricts_forms() {
        // end-relative is connector-only; in element position `start` is just an id.
        assert!(matches!(
            Value::parse("start + 20", &ctx()).unwrap(),
            Value::Relative { .. }
        ));
        // keywords are size-only.
        assert_eq!(
            Value::parse("fit", &ctx()).unwrap_err().code,
            "value.bad_form"
        );
        assert!(Value::parse("fit", &ValueCtx::connector()).is_err());
    }

    #[test]
    fn rejects_malformed() {
        for bad in [
            "",
            " ",
            "12px",
            "1e3",
            "%",
            "-%",
            "..",
            "web..right",
            "web.right@",
            "web@x",
            "1web",
            "a b",
            "web.right + -3",
            "$",
            "$ x",
        ] {
            assert!(Value::parse(bad, &ValueCtx::connector()).is_err(), "{bad}");
        }
    }

    #[test]
    fn number_errors_keep_their_codes() {
        assert_eq!(
            Value::parse("1.2345", &ctx()).unwrap_err().code,
            "number.precision"
        );
        assert_eq!(
            Value::parse("99999999", &ctx()).unwrap_err().code,
            "number.range"
        );
    }

    #[test]
    fn refs_parse_and_format() {
        let r = Ref::parse("users.rows.email.right@0.25").unwrap();
        assert_eq!(r.id.as_str(), "users");
        assert_eq!(r.parts, ["rows", "email", "right"]);
        assert_eq!(r.fraction, Some(Num::from_thousandths(250)));
        assert_eq!(r.to_string(), "users.rows.email.right@0.25");
        assert_eq!(Ref::parse("web").unwrap().to_string(), "web");
        assert_eq!(
            Ref::parse("blob.ellipse@45").unwrap().fraction,
            Some(Num::from_thousandths(45_000))
        );
        for bad in [
            "", ".a", "a.", "a..b", "a@", "a@x", "a b", "1a", "a.b c", "a@1@2", "a.B!",
        ] {
            assert!(Ref::parse(bad).is_err(), "{bad}");
        }
    }
}

/// A length: a number of diagram units or a `$token` (margins, gaps, label offsets).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Length {
    /// A fixed number.
    Fixed(Num),
    /// A token name (without the `$`).
    Token(String),
}

impl Length {
    /// Parses a number or `$token`.
    ///
    /// # Errors
    /// `value.bad_form`, `number.*`.
    pub fn parse(text: &str) -> Result<Self, Diagnostic> {
        if let Some(t) = token_name(text) {
            return Ok(Self::Token(t.to_string()));
        }
        Num::parse(text).map(Self::Fixed).map_err(|d| {
            if d.code == code::VALUE_BAD_FORM {
                bad_form(
                    text,
                    "length",
                    "Write a number of diagram units (12) or a token ($space-2).",
                )
            } else {
                d
            }
        })
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(n) => write!(f, "{n}"),
            Self::Token(t) => write!(f, "${t}"),
        }
    }
}

impl Serialize for Length {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(n) => n.serialize(s),
            Self::Token(_) => s.serialize_str(&self.to_string()),
        }
    }
}

impl JsonSchema for Length {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Length".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({
            "description": "A number of diagram units, or a $token.",
            "oneOf": [
                { "type": "number", "minimum": -10_000_000, "maximum": 10_000_000, "multipleOf": 0.001 },
                { "type": "string", "pattern": "^\\$[a-z0-9._-]+$" }
            ]
        })
    }
}
