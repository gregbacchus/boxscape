//! Badge geometry (feature 006, FR-007, FR-008, FR-012, FR-013, SC-001, SC-002; contracts/badges.md).
//!
//! Hand derivation with the test theme (mono, size 10): a glyph is 6 wide, a line 12.5 high, the badge
//! padding is 2 on every side, so a one-glyph badge is a pill of 6 + 4 = 10 by 12.5 + 4 = 16.5, centered
//! on its outline point: origin = point - (5, 8.25) (8.25 is half of 16.5, exact).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::pedantic)]

mod geom_common;

use boxscape_core::geom::result::{Rect, ResolvedGeometry};
use geom_common::geo_raw;

fn r(x: &Rect) -> (i64, i64, i64, i64) {
    (
        x.x.thousandths(),
        x.y.thousandths(),
        x.w.thousandths(),
        x.h.thousandths(),
    )
}

fn one(extra: &str, badge: &str) -> ResolvedGeometry {
    geo_raw(&format!(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [160, 40]\n{extra}    badge: {badge}\n"
    ))
}

#[test]
fn a_rectangle_badge_is_centered_on_the_top_right_corner() {
    let g = one("", "\"3\"");
    let a = &g.elements["a"];
    // Corner (160, 0): x = 160 - 5 = 155, y = 0 - 8.25.
    assert_eq!(
        r(&a.badges["top-right"].r#box),
        (155_000, -8_250, 10_000, 16_500)
    );
    // Text sits inside the padding: (155 + 2, -8.25 + 2).
    let t = &a.badges["top-right"].text;
    assert_eq!(
        (t.at.x.thousandths(), t.at.y.thousandths()),
        (157_000, -6_250)
    );
    // The box itself is unchanged.
    assert_eq!(r(&a.abs), (0, 0, 160_000, 40_000));
}

#[test]
fn a_rounded_corner_badge_sits_on_the_45_degree_point_of_the_arc() {
    // radius 14: inset = 14 - round(14 * 0.707107) = 14 - 9.899 = 4.101 from each side.
    let g = one(
        "    shape: rounded\n    style:\n      radius: 14\n",
        "\"3\"",
    );
    let b = &g.elements["a"].badges["top-right"];
    // point (155.899, 4.101); origin (150.899, 4.101 - 8.25 = -4.149).
    assert_eq!(r(&b.r#box), (150_899, -4_149, 10_000, 16_500));
}

#[test]
fn sides_use_their_midpoint_and_every_corner_is_a_corner() {
    let g = one(
        "",
        "\n      top: T\n      right: R\n      bottom: B\n      left: L\n      top-left: A\n      bottom-left: C\n      bottom-right: D",
    );
    let a = &g.elements["a"];
    let origin = |k: &str| {
        let b = r(&a.badges[k].r#box);
        (b.0, b.1)
    };
    assert_eq!(origin("top"), (75_000, -8_250));
    assert_eq!(origin("right"), (155_000, 11_750));
    assert_eq!(origin("bottom"), (75_000, 31_750));
    assert_eq!(origin("left"), (-5_000, 11_750));
    assert_eq!(origin("top-left"), (-5_000, -8_250));
    assert_eq!(origin("bottom-left"), (-5_000, 31_750));
    assert_eq!(origin("bottom-right"), (155_000, 31_750));
}

#[test]
fn an_ellipse_and_a_diamond_take_their_outline_midpoints() {
    for shape in ["ellipse", "diamond"] {
        let g = one(&format!("    shape: {shape}\n"), "\n      top: T");
        assert_eq!(
            r(&g.elements["a"].badges["top"].r#box),
            (75_000, -8_250, 10_000, 16_500)
        );
    }
}

#[test]
fn a_cylinder_badge_is_on_the_top_outline() {
    let g = one("    shape: cylinder\n", "\n      right: R");
    assert_eq!(
        r(&g.elements["a"].badges["right"].r#box),
        (155_000, 11_750, 10_000, 16_500)
    );
}

#[test]
fn odd_sizes_round_half_away_from_zero() {
    // A 41 x 21 box at the origin: top-right corner (41, 0); wide badge "ab": 12 + 4 = 16 wide.
    let g = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [41, 21]\n    badge: ab\n",
    );
    assert_eq!(
        r(&g.elements["a"].badges["top-right"].r#box),
        (33_000, -8_250, 16_000, 16_500)
    );
}

#[test]
fn a_badge_does_not_change_sizes_in_any_layout() {
    for layout in [
        "",
        "    layout:\n      mode: stack\n",
        "    layout:\n      mode: grid\n      columns: 2\n",
    ] {
        let doc = |badge: &str| {
            format!(
                "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n{layout}    children:\n      a:\n        type: box\n        text: hello\n{badge}      b:\n        type: box\n        text: there\n"
            )
        };
        let plain = geo_raw(&doc(""));
        let badged = geo_raw(&doc("        badge: \"99\"\n"));
        for id in ["a", "b", "c"] {
            assert_eq!(
                r(&plain.elements[id].abs),
                r(&badged.elements[id].abs),
                "{layout} {id}"
            );
        }
    }
}

#[test]
fn fit_boxes_with_and_without_a_badge_are_equal() {
    let with = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text: hello\n    badge: \"3\"\n",
    );
    let without = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text: hello\n",
    );
    assert_eq!(r(&with.elements["a"].abs), r(&without.elements["a"].abs));
}

#[test]
fn the_auto_canvas_includes_every_badge() {
    // Box (0, 0, 160, 40); badge reaches x 165 and y -8.25. Margin 16.
    let g = one("", "\"3\"");
    let c = r(&g.canvas);
    assert_eq!(c.0, -16_000);
    assert_eq!(c.1, -8_250 - 16_000);
    assert_eq!(c.0 + c.2, 165_000 + 16_000);
    assert_eq!(c.1 + c.3, 40_000 + 16_000);
}

#[test]
fn geometry_without_a_badge_has_no_badges_key() {
    let g = geo_raw("elements:\n  a:\n    type: box\n    at: [0, 0]\n    text: x\n");
    let json = serde_json::to_string(&g).unwrap();
    assert!(!json.contains("badges"), "{json}");
}

fn warnings(body: &str) -> Vec<String> {
    geom_common::resolution_raw(body)
        .diagnostics
        .into_iter()
        .filter(|d| d.code == "layout.badge_overlap")
        .map(|d| d.message)
        .collect()
}

#[test]
fn a_badge_covering_the_boxs_text_warns() {
    // Box 160 x 20, text "abcdefghij" (60 x 12.5) centered at x 50 to 110, y 3.75 to 16.25; the `top`
    // badge spans x 75 to 85, y -8.25 to 8.25, which overlaps it.
    let w = warnings(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [160, 20]\n    text: abcdefghij\n    badge:\n      top: x\n",
    );
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].contains("'a'") && w[0].contains("top"), "{w:?}");
}

#[test]
fn a_badge_clear_of_the_text_does_not_warn() {
    let w = warnings(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [160, 40]\n    text: hello\n    badge: \"3\"\n",
    );
    assert!(w.is_empty(), "{w:?}");
}

#[test]
fn a_box_with_every_text_and_badge_and_long_strings_resolves_within_bounds() {
    // FR-024: at most nine texts and eight badges per box; long strings are bounded by the limits.
    let long = "x".repeat(500);
    let mut body = String::from(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    text:\n",
    );
    for p in [
        "top-left",
        "top",
        "top-right",
        "left",
        "center",
        "right",
        "bottom-left",
        "bottom",
        "bottom-right",
    ] {
        body.push_str(&format!("      {p}: {long}\n"));
    }
    body.push_str("    badge:\n");
    for p in [
        "top-left",
        "top",
        "top-right",
        "left",
        "right",
        "bottom-left",
        "bottom",
        "bottom-right",
    ] {
        body.push_str(&format!("      {p}: {long}\n"));
    }
    let g = geo_raw(&body);
    assert_eq!(g.elements["a"].texts.len(), 9);
    assert_eq!(g.elements["a"].badges.len(), 8);
    // Resolving twice gives identical output (INV-D1).
    let again = geo_raw(&body);
    assert_eq!(
        serde_json::to_string(&g).unwrap(),
        serde_json::to_string(&again).unwrap()
    );
}

#[test]
fn a_badge_covering_a_corner_zone_warns_too() {
    // A `top-left` text of 30 x 12.5 at the origin; the top-left badge pill spans x -5 to 5, y -8.25 to 8.25.
    let w = warnings(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [160, 40]\n    text:\n      top-left: Title\n      bottom: x\n    badge:\n      top-left: \"1\"\n",
    );
    assert_eq!(w.len(), 1, "{w:?}");
}
