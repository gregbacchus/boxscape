//! Text zones: placement, `texts`, fit sizing and wrapping (feature 006, FR-017 to FR-021, SC-004;
//! contracts/text-zones.md). Hand derivation with the test theme (mono, size 10): a glyph is 6 wide, a
//! line 12.5 high, boxes have no padding, and `text.gap` is 8.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::pedantic)]

mod geom_common;

use boxscape_core::geom::result::{ElementGeometry, ResolvedGeometry};
use geom_common::{geo_raw, resolution_raw};

fn boxed(size: &str, extra: &str, text: &str) -> ResolvedGeometry {
    geo_raw(&format!(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n{size}{extra}    text:{text}\n"
    ))
}

fn size(g: &ResolvedGeometry) -> (i64, i64) {
    let a = &g.elements["a"].abs;
    (a.w.thousandths(), a.h.thousandths())
}

fn at(e: &ElementGeometry, pos: &str) -> (i64, i64) {
    let t = &e.texts[pos];
    (t.at.x.thousandths(), t.at.y.thousandths())
}

#[test]
fn a_lone_corner_text_keeps_a_gap_on_the_opposite_sides() {
    // "Title" is 30 x 12.5; one gap (8) to its right and below: 38 x 20.5. It sits in the corner.
    let g = boxed("", "", "\n      top-left: Title");
    assert_eq!(size(&g), (38_000, 20_500));
    assert_eq!(at(&g.elements["a"], "top-left"), (0, 0));
}

#[test]
fn a_corner_text_and_a_bottom_caption() {
    // Title 30 (lone left in its row: 30 + 8 = 38), Caption 42 (lone center: 42); width 42.
    // Height: top + gap + bottom = 12.5 + 8 + 12.5 = 33. Caption centered: x 0, y 33 - 12.5 = 20.5.
    let g = boxed("", "", "\n      top-left: Title\n      bottom: Caption");
    assert_eq!(size(&g), (42_000, 33_000));
    let a = &g.elements["a"];
    assert_eq!(at(a, "top-left"), (0, 0));
    assert_eq!(at(a, "bottom"), (0, 20_500));
    assert!(a.text.is_none());
}

#[test]
fn left_and_right_in_one_row_hold_both_and_a_gap() {
    // 12 + 8 + 12 = 32 wide, one line high; right is flush right: x = 32 - 12 = 20.
    let g = boxed("", "", "\n      left: ab\n      right: cd");
    assert_eq!(size(&g), (32_000, 12_500));
    assert_eq!(at(&g.elements["a"], "left"), (0, 0));
    assert_eq!(at(&g.elements["a"], "right"), (20_000, 0));
}

#[test]
fn a_centered_text_stays_centered_beside_a_side_text() {
    // center 18 + 2 x (12 + 8) = 58; the center is at (58 - 18) / 2 = 20.
    let g = boxed("", "", "\n      left: ab\n      center: XYZ");
    assert_eq!(size(&g), (58_000, 12_500));
    let a = &g.elements["a"];
    assert_eq!(at(a, "center"), (20_000, 0));
    assert_eq!(at(a, "left"), (0, 0));
    // `text` keeps the center text.
    assert_eq!(a.text.as_ref().unwrap().at.x.thousandths(), 20_000);
}

#[test]
fn top_center_and_bottom_rows_keep_the_middle_centered() {
    // Height: 12.5 + 2 x (12.5 + 8) = 53.5; width: all lone centers, the widest is 18.
    let g = boxed(
        "",
        "",
        "\n      top: Hi\n      center: Mid\n      bottom: Lo",
    );
    assert_eq!(size(&g), (18_000, 53_500));
    let a = &g.elements["a"];
    assert_eq!(at(a, "top"), (3_000, 0));
    // Middle row: y = (53.5 - 12.5) / 2 = 20.5; bottom flush: 53.5 - 12.5 = 41.
    assert_eq!(at(a, "center"), (3_000 - 3_000, 20_500));
    assert_eq!(at(a, "bottom"), (3_000, 41_000));
}

#[test]
fn zones_are_measured_at_their_own_font_size() {
    // `a` at size 20 is 12 wide and 25 high; `b` is 6 wide, 12.5 high: 12 + 8 + 6 = 26 by 25.
    let g = boxed(
        "",
        "",
        "\n      left:\n        text: a\n        style:\n          font.size: 20\n      right: b",
    );
    assert_eq!(size(&g), (26_000, 25_000));
    assert_eq!(at(&g.elements["a"], "right"), (20_000, 0));
}

#[test]
fn text_gap_sets_the_gap() {
    let g = boxed(
        "",
        "    style:\n      text.gap: 0\n",
        "\n      top-left: Title",
    );
    assert_eq!(size(&g), (30_000, 12_500));
    let g = boxed(
        "",
        "    style:\n      text.gap: 20\n",
        "\n      left: ab\n      right: cd",
    );
    assert_eq!(size(&g), (44_000, 12_500));
}

#[test]
fn one_axis_can_be_fixed_while_the_other_fits() {
    let g = boxed(
        "    size: [100, fit]\n",
        "",
        "\n      top-left: Title\n      bottom: Caption",
    );
    assert_eq!(size(&g), (100_000, 33_000));
    // Caption centered in 100: x = (100 - 42) / 2 = 29.
    assert_eq!(at(&g.elements["a"], "bottom"), (29_000, 20_500));
}

#[test]
fn a_zone_wraps_at_the_row_width_less_the_gap() {
    // Width 60: a lone left text may use 60 - 8 = 52; "aaa bbb ccc" is 66, so it wraps to
    // "aaa bbb" (42) and "ccc": two lines, 25 high.
    let g = boxed("    size: [60, fit]\n", "", "\n      left: aaa bbb ccc");
    assert_eq!(size(&g), (60_000, 25_000));
    let t = &g.elements["a"].texts["left"];
    assert_eq!(t.lines.len(), 2);
    assert_eq!(t.lines[0].text, "aaa bbb");
}

#[test]
fn a_fixed_box_too_small_for_its_zones_warns() {
    let r = resolution_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [40, 10]\n    text:\n      top-left: Title\n      bottom: Caption\n",
    );
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.code == "layout.text_overflow"),
        "{:?}",
        r.diagnostics
    );
}

#[test]
fn texts_are_published_only_for_a_map_and_a_plain_string_is_unchanged() {
    let plain = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text: hello\n",
    );
    assert!(plain.elements["a"].texts.is_empty());
    let single = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text:\n      center: hello\n",
    );
    assert_eq!(
        serde_json::to_string(&plain).unwrap(),
        serde_json::to_string(&single).unwrap()
    );
    // A styled center is published, and is placed like a plain one.
    let styled = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text:\n      center:\n        text: hello\n        class:\n          - muted\n",
    );
    assert_eq!(styled.elements["a"].texts.len(), 1);
}

#[test]
fn every_position_places_in_the_nine_cells() {
    // Fixed 100 x 60: row heights 12.5; middle row at y = (60 - 12.5) / 2 = 23.75; bottom at 47.5.
    // Widths: "a" is 6. Left x 0, center (100 - 6) / 2 = 47, right 94.
    let g = boxed(
        "    size: [100, 60]\n",
        "",
        "\n      top-left: a\n      top: b\n      top-right: c\n      left: d\n      center: e\n      right: f\n      bottom-left: g\n      bottom: h\n      bottom-right: i",
    );
    let a = &g.elements["a"];
    let want = [
        ("top-left", (0, 0)),
        ("top", (47_000, 0)),
        ("top-right", (94_000, 0)),
        ("left", (0, 23_750)),
        ("center", (47_000, 23_750)),
        ("right", (94_000, 23_750)),
        ("bottom-left", (0, 47_500)),
        ("bottom", (47_000, 47_500)),
        ("bottom-right", (94_000, 47_500)),
    ];
    for (k, v) in want {
        assert_eq!(at(a, k), v, "{k}");
    }
}
