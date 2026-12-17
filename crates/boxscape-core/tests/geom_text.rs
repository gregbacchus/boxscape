//! Text measurement and wrapping (contracts/numerics-and-text.md T1 to T3).
//!
//! Expected numbers are derived by hand. Sans advances come from the pinned Inter files read with an
//! independent tool (fontTools, advance × 1000 / 2048 rounded half away from zero); mono advances are
//! 600 for every glyph in JetBrains Mono. None of these values is produced by the code under test.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::text::{Align, Family, Font, advance, layout, select_font, width};
use boxscape_core::value::Num;

fn th(v: i64) -> Num {
    Num::from_thousandths(v)
}
const SANS: Font = Font {
    family: Family::Sans,
    bold: false,
};
const SANS_B: Font = Font {
    family: Family::Sans,
    bold: true,
};
const MONO: Font = Font {
    family: Family::Mono,
    bold: false,
};

#[test]
fn font_selection_maps_names_and_weights() {
    for name in ["Inter", "sans", "sans-serif", "system-ui"] {
        let s = select_font(name, 400);
        assert_eq!((s.font, s.substituted), (SANS, false), "{name}");
    }
    for name in ["mono", "monospace", "JetBrains Mono"] {
        let s = select_font(name, 400);
        assert_eq!((s.font, s.substituted), (MONO, false), "{name}");
    }
    for name in ["serif", "Comic Sans", "Helvetica, Arial"] {
        let s = select_font(name, 400);
        assert_eq!((s.font, s.substituted), (SANS, true), "{name}");
    }
    assert!(!select_font("Inter", 599).font.bold);
    assert!(select_font("Inter", 600).font.bold);
    assert!(select_font("mono", 700).font.bold);
}

#[test]
fn table_advances_match_the_font_files() {
    // Inter Regular: 1150, 2018, 496, 576, 942 font units of 2048.
    assert_eq!(advance(SANS, 'a'), 562);
    assert_eq!(advance(SANS, 'W'), 985);
    assert_eq!(advance(SANS, 'i'), 242);
    assert_eq!(advance(SANS, ' '), 281);
    assert_eq!(advance(SANS, '-'), 460);
    // Inter Bold: 1189, 2125, 555, 485, 958 of 2048.
    assert_eq!(advance(SANS_B, 'a'), 581);
    assert_eq!(advance(SANS_B, 'W'), 1038);
    assert_eq!(advance(SANS_B, 'i'), 271);
    assert_eq!(advance(SANS_B, ' '), 237);
    assert_eq!(advance(SANS_B, '-'), 468);
    // JetBrains Mono: every glyph is 600.
    for c in ['a', 'W', 'i', ' ', '-', 'M'] {
        assert_eq!(advance(MONO, c), 600, "{c}");
        assert_eq!(
            advance(
                Font {
                    family: Family::Mono,
                    bold: true
                },
                c
            ),
            600,
            "{c}"
        );
    }
}

#[test]
fn fallback_advances() {
    assert_eq!(advance(SANS, '中'), 1000); // CJK ideograph
    assert_eq!(advance(SANS, '한'), 1000); // Hangul
    assert_eq!(advance(SANS, 'Ａ'), 1000); // full-width form
    assert_eq!(advance(SANS, '😀'), 1000); // emoji
    assert_eq!(advance(SANS, '\u{0301}'), 0); // combining acute
    assert_eq!(advance(SANS, '☃'), 600); // not in the table
    assert_eq!(advance(SANS, '\t'), 0); // control
    assert_eq!(advance(SANS, '\u{7}'), 0);
}

#[test]
fn width_is_one_rounding_of_the_summed_advances() {
    assert_eq!(width("a", SANS, th(16_000)), th(8_992));
    assert_eq!(width("Wi", SANS, th(16_000)), th(19_632));
    assert_eq!(width("a a", SANS, th(16_000)), th(22_480));
    // 562 x 1.001 = 562.562 -> 563
    assert_eq!(width("a", SANS, th(1_001)), th(563));
    // 460 x 0.025 = 11.5 -> 12 (half away from zero)
    assert_eq!(width("-", SANS, th(25)), th(12));
    // rounding once, not per glyph: 281 x 0.002 = 0.562 -> 1, but "   " is 843 x 0.002 = 1.686 -> 2
    assert_eq!(width("   ", SANS, th(2)), th(2));
    assert_eq!(width("abc", MONO, th(10_000)), th(18_000));
    assert_eq!(width("中", SANS, th(16_000)), th(16_000));
    assert_eq!(width("", SANS, th(16_000)), th(0));
}

fn lines(t: &boxscape_core::geom::text::TextLayout) -> Vec<&str> {
    t.lines.iter().map(|l| l.text.as_str()).collect()
}

#[test]
fn explicit_newlines_always_break_and_nothing_wraps_without_a_width() {
    let t = layout("ab cd\nef", MONO, th(10_000), th(1_250), None, Align::Start);
    assert_eq!(lines(&t), ["ab cd", "ef"]);
    assert_eq!(t.width, th(30_000));
    assert_eq!(t.height, th(25_000));
    assert!(!t.overflow);
    let t = layout(
        "ab\ncd",
        MONO,
        th(10_000),
        th(1_250),
        Some(th(100_000)),
        Align::Start,
    );
    assert_eq!(lines(&t), ["ab", "cd"]);
}

#[test]
fn wrapping_breaks_after_spaces_and_hyphens_and_drops_spaces_at_breaks() {
    let t = layout(
        "ab cd ef",
        MONO,
        th(10_000),
        th(1_250),
        Some(th(30_000)),
        Align::Start,
    );
    assert_eq!(lines(&t), ["ab cd", "ef"]);
    assert_eq!(t.width, th(30_000));
    assert_eq!(t.height, th(25_000));
    let t = layout(
        "ab-cd-ef",
        MONO,
        th(10_000),
        th(1_250),
        Some(th(24_000)),
        Align::Start,
    );
    assert_eq!(lines(&t), ["ab-", "cd-", "ef"]);
}

#[test]
fn an_over_long_word_takes_its_own_line_and_overflows() {
    let t = layout(
        "abcdefgh ij",
        MONO,
        th(10_000),
        th(1_250),
        Some(th(24_000)),
        Align::Start,
    );
    assert_eq!(lines(&t), ["abcdefgh", "ij"]);
    assert!(t.overflow);
    assert_eq!(t.width, th(48_000));
}

#[test]
fn line_height_is_one_rounding_of_size_times_the_token() {
    let one = |size, lh| layout("a", MONO, th(size), th(lh), None, Align::Start).height;
    assert_eq!(one(16_000, 1_250), th(20_000));
    assert_eq!(one(10_001, 1_250), th(12_501)); // 12501.25
    assert_eq!(one(10_002, 1_250), th(12_503)); // 12502.5 rounds away from zero
}

#[test]
fn line_positions_follow_alignment() {
    let t = layout("abcd\nab", MONO, th(10_000), th(1_000), None, Align::Start);
    assert_eq!((t.lines[0].x, t.lines[1].x), (th(0), th(0)));
    assert_eq!((t.lines[0].y, t.lines[1].y), (th(0), th(10_000)));
    let t = layout("abcd\nab", MONO, th(10_000), th(1_000), None, Align::End);
    assert_eq!((t.lines[0].x, t.lines[1].x), (th(0), th(12_000)));
    let t = layout("abcd\nab", MONO, th(10_000), th(1_000), None, Align::Center);
    assert_eq!((t.lines[0].x, t.lines[1].x), (th(0), th(6_000)));
}
