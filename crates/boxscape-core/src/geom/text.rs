//! Text measurement and wrapping (contracts/numerics-and-text.md T1 to T3).
//!
//! Pure and integer-only. Widths are `round(Σ advance × size / 1000)` with one rounding (P-text).

use super::metrics;
use super::result::{Point, TextBox, TextLine};
use crate::value::Num;

/// A reference font family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// Inter.
    Sans,
    /// `JetBrains Mono`.
    Mono,
}

impl Family {
    /// The name used in the resolved geometry.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sans => "sans",
            Self::Mono => "mono",
        }
    }
}

/// A reference family and weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Font {
    /// The family.
    pub family: Family,
    /// True for the bold table (weight 600 or more).
    pub bold: bool,
}

/// The result of font selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSelection {
    /// The reference font to measure with.
    pub font: Font,
    /// True when the requested family is not an exact reference name (`text.font_substituted`).
    pub substituted: bool,
}

/// Horizontal alignment of lines inside the text box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Lines start at the left edge.
    Start,
    /// Lines are centered.
    Center,
    /// Lines end at the right edge.
    End,
}

/// Weight at which the bold table is used.
pub const BOLD_WEIGHT: u32 = 600;
/// Advance for code points that are not in a table (thousandths of an em).
pub const UNLISTED_ADVANCE: u32 = 600;
/// Advance for CJK, Hangul, full-width forms and emoji.
pub const WIDE_ADVANCE: u32 = 1000;

/// Selects the reference font for a requested family and weight (T1).
#[must_use]
pub fn select_font(family: &str, weight: u32) -> FontSelection {
    let key = family.trim().to_ascii_lowercase();
    let (family, substituted) = match key.as_str() {
        "inter" | "sans" | "sans-serif" | "system-ui" => (Family::Sans, false),
        "mono" | "monospace" | "jetbrains mono" => (Family::Mono, false),
        _ => (Family::Sans, true),
    };
    FontSelection {
        font: Font {
            family,
            bold: weight >= BOLD_WEIGHT,
        },
        substituted,
    }
}

fn in_ranges(cp: u32, ranges: &[(u32, u32)]) -> bool {
    ranges.iter().any(|&(lo, hi)| cp >= lo && cp <= hi)
}

/// Combining marks measure zero.
const COMBINING: [(u32, u32); 5] = [
    (0x0300, 0x036F),
    (0x1AB0, 0x1AFF),
    (0x1DC0, 0x1DFF),
    (0x20D0, 0x20FF),
    (0xFE20, 0xFE2F),
];

/// Wide ranges: Hangul Jamo, CJK and related blocks, Hangul syllables, compatibility ideographs,
/// full-width forms, emoji and the supplementary ideographic planes.
const WIDE: [(u32, u32); 9] = [
    (0x1100, 0x11FF),
    (0x2E80, 0xA4CF),
    (0xAC00, 0xD7AF),
    (0xF900, 0xFAFF),
    (0xFE30, 0xFE4F),
    (0xFF00, 0xFF60),
    (0xFFE0, 0xFFE6),
    (0x1F000, 0x1FAFF),
    (0x20000, 0x3FFFF),
];

/// The table for a font.
const fn table(font: Font) -> &'static [(u32, u16)] {
    match (font.family, font.bold) {
        (Family::Sans, false) => metrics::sans_regular::ADVANCES,
        (Family::Sans, true) => metrics::sans_bold::ADVANCES,
        (Family::Mono, false) => metrics::mono_regular::ADVANCES,
        (Family::Mono, true) => metrics::mono_bold::ADVANCES,
    }
}

/// The advance of `ch` in thousandths of an em (T2).
#[must_use]
pub fn advance(font: Font, ch: char) -> u32 {
    let cp = u32::from(ch);
    if cp < 0x20 || (0x7F..=0x9F).contains(&cp) || in_ranges(cp, &COMBINING) {
        return 0;
    }
    if let Some(a) = metrics::lookup(table(font), cp) {
        return u32::from(a);
    }
    if in_ranges(cp, &WIDE) {
        return WIDE_ADVANCE;
    }
    UNLISTED_ADVANCE
}

/// `round(n × m / 1000)` half away from zero for non-negative `n` (an advance sum) and `m`.
fn scaled(sum: u64, size: Num) -> Num {
    let m = i128::from(size.thousandths());
    let n = i128::from(sum) * m;
    let q = (2 * n.abs() + 1000) / 2000;
    let q = if n < 0 { -q } else { q };
    Num::from_thousandths(i64::try_from(q).unwrap_or(i64::MAX))
}

/// The width of `text` in thousandths of a diagram unit (T2): one rounding of the summed advances.
#[must_use]
pub fn width(text: &str, font: Font, size: Num) -> Num {
    scaled(
        text.chars().map(|c| u64::from(advance(font, c))).sum(),
        size,
    )
}

/// The laid-out lines of a piece of text (T3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLayout {
    /// The lines with their offsets inside the text box.
    pub lines: Vec<TextLine>,
    /// Widest line.
    pub width: Num,
    /// Number of lines times the line height.
    pub height: Num,
    /// True when a word wider than the available width took its own line.
    pub overflow: bool,
}

impl TextLayout {
    /// The geometry record for this layout.
    #[must_use]
    pub fn into_box(self, at: Point, font: Font, substituted: bool) -> TextBox {
        TextBox {
            at,
            lines: self.lines,
            width: self.width,
            height: self.height,
            font: format!(
                "{}{}",
                font.family.name(),
                if font.bold { "-bold" } else { "" }
            ),
            substituted,
            rotate: 0,
        }
    }
}

/// A run of text up to and including one break opportunity.
fn segments<'a>(line: &'a str, extra: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, ch) in line.char_indices() {
        if ch == ' ' || ch == '-' || extra.contains(ch) {
            let end = i + ch.len_utf8();
            if let Some(s) = line.get(start..end) {
                out.push(s);
            }
            start = end;
        }
    }
    if let Some(s) = line.get(start..) {
        if !s.is_empty() {
            out.push(s);
        }
    }
    out
}

fn sum_of(font: Font, s: &str) -> u64 {
    s.chars().map(|c| u64::from(advance(font, c))).sum()
}

/// `s` without trailing spaces.
fn trimmed(s: &str) -> &str {
    s.trim_end_matches(' ')
}

/// Wraps one explicit line into visual lines at `avail`, returning them and the overflow flag.
fn wrap(line: &str, font: Font, size: Num, avail: Num, extra: &str) -> (Vec<String>, bool) {
    let mut out = Vec::new();
    let mut overflow = false;
    let mut cur = String::new();
    for seg in segments(line, extra) {
        let candidate = format!("{cur}{seg}");
        let fits = scaled(sum_of(font, trimmed(&candidate)), size) <= avail;
        if fits || cur.is_empty() {
            if !fits {
                overflow = true;
            }
            cur = candidate;
        } else {
            out.push(trimmed(&cur).to_string());
            overflow |= scaled(sum_of(font, trimmed(seg)), size) > avail;
            cur = seg.to_string();
        }
    }
    if !cur.is_empty() || out.is_empty() {
        out.push(trimmed(&cur).to_string());
    }
    (out, overflow)
}

/// Lays text out (T3). `line_height` is the `line.height` token (`1250` is 1.25); `avail` is the
/// definite width, `None` when the text has none (then only explicit newlines break).
#[must_use]
pub fn layout(
    text: &str,
    font: Font,
    size: Num,
    line_height: Num,
    avail: Option<Num>,
    align: Align,
) -> TextLayout {
    layout_breaking(text, font, size, line_height, avail, align, "")
}

/// [`layout`], also allowing a line to break after any character of `extra`.
#[must_use]
pub fn layout_breaking(
    text: &str,
    font: Font,
    size: Num,
    line_height: Num,
    avail: Option<Num>,
    align: Align,
    extra: &str,
) -> TextLayout {
    let mut visual: Vec<String> = Vec::new();
    let mut overflow = false;
    for line in text.split('\n') {
        match avail {
            Some(a) => {
                let (ls, o) = wrap(line, font, size, a, extra);
                overflow |= o;
                visual.extend(ls);
            }
            None => visual.push(line.to_string()),
        }
    }
    let widths: Vec<Num> = visual.iter().map(|l| width(l, font, size)).collect();
    let max = widths
        .iter()
        .copied()
        .max()
        .unwrap_or(Num::from_thousandths(0));
    let lh = scaled(u64::try_from(line_height.thousandths()).unwrap_or(0), size);
    let mut lines = Vec::with_capacity(visual.len());
    for (i, (t, w)) in visual.into_iter().zip(widths).enumerate() {
        let gap = max.thousandths() - w.thousandths();
        let x = match align {
            Align::Start => 0,
            Align::End => gap,
            Align::Center => div_round(gap, 2),
        };
        let y = i64::try_from(i)
            .unwrap_or(i64::MAX)
            .saturating_mul(lh.thousandths());
        lines.push(TextLine {
            text: t,
            x: Num::from_thousandths(x),
            y: Num::from_thousandths(y),
            width: w,
        });
    }
    let count = i64::try_from(lines.len()).unwrap_or(i64::MAX);
    TextLayout {
        lines,
        width: max,
        height: Num::from_thousandths(count.saturating_mul(lh.thousandths())),
        overflow,
    }
}

/// `round(a / n)` half away from zero.
fn div_round(a: i64, n: i64) -> i64 {
    let q = (2 * a.abs() + n) / (2 * n);
    if a < 0 { -q } else { q }
}
