//! Text inside boxes and text elements: wrapping, placement and warnings (contracts/layout.md L10).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

#[test]
fn max_width_wraps_the_text_and_caps_the_box() {
    // mono 10: 6 per glyph. "ab cd ef" at max-width 30: lines "ab cd" (30) and "ef"; box 30 x 25
    let g = geo("elements:\n  t:\n    type: text\n    text: ab cd ef\n    max-width: 30\n");
    assert_eq!(bx(&g, "t"), (0, 0, 30_000, 25_000));
    let t = g.elements["t"].text.as_ref().unwrap();
    assert_eq!(t.lines.len(), 2);
    assert_eq!(t.lines[0].text, "ab cd");
}

#[test]
fn padding_comes_off_the_available_width() {
    // max-width 40 less padding 5 + 5 = 30 available: the same two lines; box 40 wide, 25 + 10 high
    let g = geo(
        "elements:\n  t:\n    type: box\n    text: ab cd ef\n    max-width: 40\n    style:\n      padding: 5\n",
    );
    assert_eq!(bx(&g, "t"), (0, 0, 40_000, 35_000));
}

#[test]
fn no_definite_width_means_no_wrapping() {
    let g = geo("elements:\n  t:\n    type: text\n    text: ab cd ef gh\n");
    assert_eq!(g.elements["t"].text.as_ref().unwrap().lines.len(), 1);
    assert_eq!(bx(&g, "t").2, 11 * 6_000); // "ab cd ef gh" is 11 glyphs
}

#[test]
fn a_fixed_width_wraps_the_text() {
    let g = geo("elements:\n  t:\n    type: box\n    text: ab cd ef\n    size: [30, fit]\n");
    assert_eq!(g.elements["t"].text.as_ref().unwrap().lines.len(), 2);
    assert_eq!(bx(&g, "t").3, 25_000);
}

#[test]
fn box_text_is_centered_and_text_elements_start_at_the_corner() {
    // box 100 x 50, text "ab" = 12 wide x 12.5 high: centered at (44, 18.75 -> 18.75)
    let g = geo("elements:
  b:
    type: box
    text: ab
    at: [10, 10]
    size: [100, 50]
  t:
    type: text
    text: ab
    at: [200, 10]
    size: [100, 50]
");
    let b = g.elements["b"].text.as_ref().unwrap();
    assert_eq!(
        (b.at.x.thousandths(), b.at.y.thousandths()),
        (54_000, 28_750)
    );
    let t = g.elements["t"].text.as_ref().unwrap();
    assert_eq!(
        (t.at.x.thousandths(), t.at.y.thousandths()),
        (200_000, 10_000)
    );
}

#[test]
fn a_font_outside_the_reference_set_is_reported_once_per_family() {
    let r = resolution(
        "elements:
  a:
    type: box
    text: x
    style:
      font.family: Comic Sans
  b:
    type: box
    text: y
    style:
      font.family: Comic Sans
  c:
    type: box
    text: z
    style:
      font.family: serif
",
    );
    assert!(r.geometry.is_some());
    let w: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "text.font_substituted")
        .collect();
    assert_eq!(w.len(), 2, "{:?}", r.diagnostics);
    assert!(w[0].message.contains("Comic Sans") && w[0].message.contains("sans"));
    assert!(
        r.geometry.unwrap().elements["a"]
            .text
            .as_ref()
            .unwrap()
            .substituted
    );
}

#[test]
fn an_over_long_word_and_a_box_too_short_for_its_text_warn() {
    let r = resolution(
        "elements:
  w:
    type: box
    text: abcdefghij
    size: [30, fit]
  h:
    type: box
    text: ab
    at: [0, 100]
    size: [50, 5]
",
    );
    let n = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "layout.text_overflow")
        .count();
    assert_eq!(n, 2, "{:?}", r.diagnostics);
    assert!(r.geometry.is_some());
}
