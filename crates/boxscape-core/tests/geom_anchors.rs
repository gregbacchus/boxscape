//! Published anchors per shape (contracts/anchors-and-spacing.md A1, A6). Values hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::anchors::{anchor, anchor_names};
use boxscape_core::model::element::Shape;

/// Box (10, 20) 100 x 60 du: right 110, bottom 80, center (60, 50).
const R: [i64; 4] = [10_000, 20_000, 100_000, 60_000];

fn a(shape: Shape, radius: i64, name: &str) -> Option<(i64, i64)> {
    anchor(shape, R, radius, name).map(|p| (p[0], p[1]))
}

#[test]
fn rectangle_has_sides_corners_and_center() {
    let s = Shape::Rectangle;
    assert_eq!(a(s, 0, "top"), Some((60_000, 20_000)));
    assert_eq!(a(s, 0, "right"), Some((110_000, 50_000)));
    assert_eq!(a(s, 0, "bottom"), Some((60_000, 80_000)));
    assert_eq!(a(s, 0, "left"), Some((10_000, 50_000)));
    assert_eq!(a(s, 0, "top-left"), Some((10_000, 20_000)));
    assert_eq!(a(s, 0, "top-right"), Some((110_000, 20_000)));
    assert_eq!(a(s, 0, "bottom-left"), Some((10_000, 80_000)));
    assert_eq!(a(s, 0, "bottom-right"), Some((110_000, 80_000)));
    assert_eq!(a(s, 0, "center"), Some((60_000, 50_000)));
    assert_eq!(a(s, 0, "ne"), None);
}

#[test]
fn rounded_corners_are_arc_midpoints() {
    // r = 10: 10 - round(10 * 0.707107) = 10 - 7.071 = 2.929 inside each corner.
    let s = Shape::Rounded;
    assert_eq!(a(s, 10_000, "top-left"), Some((12_929, 22_929)));
    assert_eq!(a(s, 10_000, "top-right"), Some((107_071, 22_929)));
    assert_eq!(a(s, 10_000, "bottom-left"), Some((12_929, 77_071)));
    assert_eq!(a(s, 10_000, "bottom-right"), Some((107_071, 77_071)));
    assert_eq!(a(s, 10_000, "top"), Some((60_000, 20_000)));
}

#[test]
fn rounded_radius_is_clamped_to_half_the_short_side() {
    // r = 99 clamps to 30; 30 - round(30 * 0.707107) = 30 - 21.213 = 8.787.
    assert_eq!(
        a(Shape::Rounded, 99_000, "top-left"),
        Some((10_000 + 8_787, 20_000 + 8_787))
    );
}

#[test]
fn ellipse_diagonals_use_the_inverse_square_root_of_two() {
    // a = 50, b = 30: dx = round(35.3553) = 35.355, dy = round(21.2132) = 21.213.
    let s = Shape::Ellipse;
    assert_eq!(a(s, 0, "ne"), Some((95_355, 28_787)));
    assert_eq!(a(s, 0, "se"), Some((95_355, 71_213)));
    assert_eq!(a(s, 0, "sw"), Some((24_645, 71_213)));
    assert_eq!(a(s, 0, "nw"), Some((24_645, 28_787)));
    assert_eq!(a(s, 0, "n"), a(s, 0, "top"));
    assert_eq!(a(s, 0, "e"), a(s, 0, "right"));
    assert_eq!(a(s, 0, "s"), a(s, 0, "bottom"));
    assert_eq!(a(s, 0, "w"), a(s, 0, "left"));
    assert_eq!(a(s, 0, "top-left"), None);
}

#[test]
fn diamond_has_vertices_and_edge_midpoints() {
    let s = Shape::Diamond;
    assert_eq!(a(s, 0, "top"), Some((60_000, 20_000)));
    assert_eq!(a(s, 0, "right"), Some((110_000, 50_000)));
    assert_eq!(a(s, 0, "bottom"), Some((60_000, 80_000)));
    assert_eq!(a(s, 0, "left"), Some((10_000, 50_000)));
    assert_eq!(a(s, 0, "ne"), Some((85_000, 35_000)));
    assert_eq!(a(s, 0, "se"), Some((85_000, 65_000)));
    assert_eq!(a(s, 0, "sw"), Some((35_000, 65_000)));
    assert_eq!(a(s, 0, "nw"), Some((35_000, 35_000)));
    assert_eq!(a(s, 0, "top-left"), None);
}

#[test]
fn cylinder_adds_cap_centers() {
    // ry = round(min(100, 60) / 6) = 10.
    let s = Shape::Cylinder;
    assert_eq!(a(s, 0, "top-center"), Some((60_000, 30_000)));
    assert_eq!(a(s, 0, "bottom-center"), Some((60_000, 70_000)));
    assert_eq!(a(s, 0, "top"), Some((60_000, 20_000)));
    assert_eq!(a(s, 0, "bottom-right"), Some((110_000, 80_000)));
}

#[test]
fn horizontal_cylinder_has_its_caps_left_and_right() {
    // R is 100 x 60, so the cap half-width is round(60 / 6) = 10 and the cap centers are 10 in
    // from each end; the corners are the box corners, as for the upright cylinder.
    let s = Shape::CylinderHorizontal;
    assert_eq!(a(s, 0, "left-center"), Some((20_000, 50_000)));
    assert_eq!(a(s, 0, "right-center"), Some((100_000, 50_000)));
    assert_eq!(a(s, 0, "top"), Some((60_000, 20_000)));
    assert_eq!(a(s, 0, "bottom"), Some((60_000, 80_000)));
    assert_eq!(a(s, 0, "left"), Some((10_000, 50_000)));
    assert_eq!(a(s, 0, "right"), Some((110_000, 50_000)));
    assert_eq!(a(s, 0, "top-left"), Some((10_000, 20_000)));
    assert_eq!(a(s, 0, "top-right"), Some((110_000, 20_000)));
    assert_eq!(a(s, 0, "bottom-left"), Some((10_000, 80_000)));
    assert_eq!(a(s, 0, "bottom-right"), Some((110_000, 80_000)));
    assert_eq!(a(s, 0, "center"), Some((60_000, 50_000)));
    // the vertical names do not apply
    assert_eq!(a(s, 0, "top-center"), None);
    assert_eq!(a(Shape::Cylinder, 0, "left-center"), None);
}

#[test]
fn a_slot_box_uses_the_rectangle_family() {
    let slot = [0, 0, 80_000, 20_000];
    let p = anchor(Shape::Rectangle, slot, 0, "bottom").unwrap();
    assert_eq!((p[0], p[1]), (40_000, 20_000));
}

#[test]
fn the_published_name_lists_match_the_shapes() {
    assert_eq!(
        anchor_names(Shape::Rectangle),
        [
            "top",
            "right",
            "bottom",
            "left",
            "top-left",
            "top-right",
            "bottom-left",
            "bottom-right",
            "center"
        ]
    );
    assert!(anchor_names(Shape::Cylinder).contains(&"top-center"));
    assert!(anchor_names(Shape::Ellipse).contains(&"nw"));
    for s in Shape::ALL {
        for n in anchor_names(s) {
            assert!(anchor(s, R, 5_000, n).is_some(), "{s:?} {n}");
        }
    }
}

mod geom_common;

#[test]
fn resolution_publishes_the_anchors_of_every_element() {
    let g = geom_common::geo(
        "elements:\n  d:\n    type: box\n    shape: diamond\n    at: [10, 20]\n    size: [100, 60]\n",
    );
    let anchors = &g.elements["d"].anchors;
    let ne = anchors["ne"];
    assert_eq!((ne.x.thousandths(), ne.y.thousandths()), (85_000, 35_000));
    assert_eq!(anchors.len(), anchor_names(Shape::Diamond).len());
}

#[test]
fn a_relative_reference_uses_the_shape_anchor() {
    // e sits at the diamond's ne anchor (85, 35).
    let g = geom_common::geo(
        "elements:\n  d:\n    type: box\n    shape: diamond\n    at: [10, 20]\n    size: [100, 60]\n  e:\n    type: box\n    at: [d.ne, d.ne]\n    size: [4, 4]\n",
    );
    assert_eq!(geom_common::abs(&g, "e"), (85_000, 35_000, 4_000, 4_000));
}
