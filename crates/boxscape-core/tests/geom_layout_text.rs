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

// A diamond's usable text area is its inscribed rectangle: half the width by half the height, less
// padding (feature 005, contracts/default-size.md D6). Mono 10: 6 per glyph, 12.5 per line.

#[test]
fn a_fit_diamond_is_twice_its_text() {
    let g = geo("elements:\n  d:\n    type: box\n    shape: diamond\n    text: ab\n");
    assert_eq!(bx(&g, "d"), (0, 0, 24_000, 25_000));
}

#[test]
fn a_fixed_width_diamond_wraps_to_half_its_width() {
    // width 60 -> 30 available: "ab cd" / "ef" = 2 lines = 25 high -> the diamond is 50 high
    let g = geo(
        "elements:\n  d:\n    type: box\n    shape: diamond\n    text: ab cd ef\n    size: [60, fit]\n",
    );
    assert_eq!(g.elements["d"].text.as_ref().unwrap().lines.len(), 2);
    assert_eq!(bx(&g, "d"), (0, 0, 60_000, 50_000));
    assert!(errors_and_warnings("elements:\n  d:\n    type: box\n    shape: diamond\n    text: ab cd ef\n    size: [60, fit]\n").is_empty());
}

#[test]
fn a_fixed_size_diamond_warns_when_text_exceeds_its_inscribed_area() {
    // 60 x 30 -> 30 x 15 inscribed; two lines are 25 high
    let d = errors_and_warnings(
        "elements:\n  d:\n    type: box\n    shape: diamond\n    text: ab cd ef\n    size: [60, 30]\n",
    );
    assert!(d.iter().any(|d| d.code == "layout.text_overflow"));
}

fn errors_and_warnings(body: &str) -> Vec<boxscape_core::diag::Diagnostic> {
    resolution(body).diagnostics.clone()
}

// A cylinder's text lives in the body next to its end face: the box less two cap half-sizes on the cap
// axis, taken from the face side (feature 005, contracts/cylinders.md C5). Cap half-size is
// round(min(w, h) / 6). Mono 10: 6 per glyph, 12.5 per line.

fn cylinder(shape: &str, text: &str, size: &str) -> String {
    format!(
        "elements:\n  c:\n    type: box\n    shape: {shape}\n    text: {text}\n    size: {size}\n"
    )
}

fn text_at(g: &boxscape_core::geom::result::ResolvedGeometry) -> (i64, i64) {
    let t = g.elements.get("c").unwrap().text.as_ref().unwrap();
    (t.at.x.thousandths(), t.at.y.thousandths())
}

#[test]
fn text_is_centered_below_the_top_face_of_a_cylinder() {
    // cap 10: the body runs y 20..60, so "ab" (12 x 12.5) sits at x 24, y 20 + (40 - 12.5) / 2 = 33.75
    let g = geo(&cylinder("cylinder", "ab", "[60, 60]"));
    assert_eq!(text_at(&g), (24_000, 33_750));
}

#[test]
fn text_is_centered_right_of_the_left_face_of_a_horizontal_cylinder() {
    // the body runs x 20..60: x = 20 + (40 - 12) / 2 = 34; y = (60 - 12.5) / 2 = 23.75
    let g = geo(&cylinder("cylinder-horizontal", "ab", "[60, 60]"));
    assert_eq!(text_at(&g), (34_000, 23_750));
}

#[test]
fn a_fit_height_cylinder_leaves_room_for_its_cap() {
    // H = text + 2 * cap with cap = H / 6, so H = 1.5 * 12.5 = 18.75
    let g = geo(&cylinder("cylinder", "ab", "[60, fit]"));
    assert_eq!(bx(&g, "c").3, 18_750);
    // a narrow cylinder caps at w / 6: two lines (25) + 2 * 5 = 35
    let g = geo(&cylinder("cylinder", "ab cd ef gh", "[30, fit]"));
    assert_eq!(bx(&g, "c").3, 35_000);
}

#[test]
fn a_fit_width_horizontal_cylinder_leaves_room_for_its_cap() {
    // W = text + 2 * cap with cap = W / 6, so W = 1.5 * 12 = 18
    let g = geo(&cylinder("cylinder-horizontal", "ab", "[fit, 60]"));
    assert_eq!(bx(&g, "c").2, 18_000);
}

#[test]
fn a_horizontal_cylinder_wraps_inside_its_body() {
    // width 60 less two caps of 10 = 40 available: "ab cd ef" (48) wraps to two lines
    let g = geo(&cylinder("cylinder-horizontal", "ab cd ef", "[60, 60]"));
    assert_eq!(g.elements["c"].text.as_ref().unwrap().lines.len(), 2);
}

#[test]
fn a_cylinder_warns_when_text_is_taller_than_its_body() {
    // [30, 30]: cap 5, body 20 high; "ab cd ef" wraps to two lines of 25
    let r = resolution(&cylinder("cylinder", "ab cd ef", "[30, 30]"));
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.code == "layout.text_overflow")
    );
}

#[test]
fn a_short_horizontal_cylinder_wraps_by_its_real_cap() {
    // [60, 30]: cap = 30 / 6 = 5, so 60 - 10 = 50 is available and "ab cd ef" (48) stays on one line
    let g = geo(&cylinder("cylinder-horizontal", "ab cd ef", "[60, 30]"));
    assert_eq!(
        g.elements
            .get("c")
            .unwrap()
            .text
            .as_ref()
            .unwrap()
            .lines
            .len(),
        1
    );
}
