//! `side@f` outline points per shape (contracts/anchors-and-spacing.md A2). Hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::anchors::side_point;
use boxscape_core::model::connector::Side;
use boxscape_core::model::element::Shape;

/// Box (10, 20) 100 x 60 du: right 110, bottom 80, center (60, 50).
const R: [i64; 4] = [10_000, 20_000, 100_000, 60_000];

fn p(shape: Shape, radius: i64, side: Side, f: i64) -> (i64, i64) {
    let v = side_point(shape, R, radius, side, f);
    (v[0], v[1])
}

#[test]
fn rectangle_walks_each_side_from_its_start() {
    let s = Shape::Rectangle;
    assert_eq!(p(s, 0, Side::Top, 0), (10_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 300), (40_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 500), (60_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 1000), (110_000, 20_000));
    assert_eq!(p(s, 0, Side::Bottom, 0), (10_000, 80_000));
    assert_eq!(p(s, 0, Side::Bottom, 300), (40_000, 80_000));
    assert_eq!(p(s, 0, Side::Left, 0), (10_000, 20_000));
    assert_eq!(p(s, 0, Side::Left, 300), (10_000, 38_000));
    assert_eq!(p(s, 0, Side::Right, 500), (110_000, 50_000));
    assert_eq!(p(s, 0, Side::Right, 1000), (110_000, 80_000));
}

#[test]
fn rounded_stays_on_the_straight_portion() {
    let s = Shape::Rounded;
    assert_eq!(p(s, 10_000, Side::Top, 0), (20_000, 20_000));
    assert_eq!(p(s, 10_000, Side::Top, 300), (40_000, 20_000));
    assert_eq!(p(s, 10_000, Side::Top, 1000), (100_000, 20_000));
    assert_eq!(p(s, 10_000, Side::Left, 0), (10_000, 30_000));
    assert_eq!(p(s, 10_000, Side::Left, 1000), (10_000, 70_000));
    assert_eq!(p(s, 10_000, Side::Right, 500), (110_000, 50_000));
}

#[test]
fn ellipse_follows_the_curve() {
    let s = Shape::Ellipse;
    assert_eq!(p(s, 0, Side::Top, 0), (10_000, 50_000));
    // dx = -20: y = 50 - sqrt(30^2 (50^2 - 20^2) / 50^2) = 50 - 27.495 = 22.505
    assert_eq!(p(s, 0, Side::Top, 300), (40_000, 22_505));
    assert_eq!(p(s, 0, Side::Top, 500), (60_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 1000), (110_000, 50_000));
    assert_eq!(p(s, 0, Side::Bottom, 300), (40_000, 77_495));
    // dy = -12: x = 60 -/+ sqrt(50^2 (30^2 - 12^2) / 30^2) = 60 -/+ 45.826
    assert_eq!(p(s, 0, Side::Left, 300), (14_174, 38_000));
    assert_eq!(p(s, 0, Side::Right, 300), (105_826, 38_000));
}

#[test]
fn diamond_follows_its_edges() {
    let s = Shape::Diamond;
    // y = 50 - round(30 * 60 / 100) = 32
    assert_eq!(p(s, 0, Side::Top, 300), (40_000, 32_000));
    assert_eq!(p(s, 0, Side::Top, 500), (60_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 1000), (110_000, 50_000));
    assert_eq!(p(s, 0, Side::Top, 0), (10_000, 50_000));
    assert_eq!(p(s, 0, Side::Bottom, 300), (40_000, 68_000));
    // x = 60 -/+ round(18 * 100 / 60) = 60 -/+ 30
    assert_eq!(p(s, 0, Side::Left, 300), (30_000, 38_000));
    assert_eq!(p(s, 0, Side::Right, 300), (90_000, 38_000));
}

#[test]
fn cylinder_has_curved_caps_and_straight_sides() {
    let s = Shape::Cylinder;
    // ry = 10; dx = -20: sqrt(10^2 (50^2 - 20^2) / 50^2) = 9.165
    assert_eq!(p(s, 0, Side::Top, 300), (40_000, 20_835));
    assert_eq!(p(s, 0, Side::Bottom, 300), (40_000, 79_165));
    assert_eq!(p(s, 0, Side::Top, 500), (60_000, 20_000));
    assert_eq!(p(s, 0, Side::Top, 0), (10_000, 30_000));
    assert_eq!(p(s, 0, Side::Left, 300), (10_000, 38_000));
    assert_eq!(p(s, 0, Side::Left, 0), (10_000, 30_000));
    assert_eq!(p(s, 0, Side::Right, 1000), (110_000, 70_000));
}

#[test]
fn horizontal_cylinder_has_curved_ends_and_straight_top_and_bottom() {
    let s = Shape::CylinderHorizontal;
    // cap half-width 10; the straight run is x 20..100
    assert_eq!(p(s, 0, Side::Top, 300), (40_000, 20_000));
    assert_eq!(p(s, 0, Side::Bottom, 300), (40_000, 80_000));
    assert_eq!(p(s, 0, Side::Top, 0), (20_000, 20_000));
    assert_eq!(p(s, 0, Side::Bottom, 1000), (100_000, 80_000));
    // left end, 18 down: dy = -12, sqrt(10^2 (30^2 - 12^2) / 30^2) = 9.165
    assert_eq!(p(s, 0, Side::Left, 300), (10_835, 38_000));
    assert_eq!(p(s, 0, Side::Right, 300), (109_165, 38_000));
    assert_eq!(p(s, 0, Side::Left, 500), (10_000, 50_000));
    assert_eq!(p(s, 0, Side::Right, 500), (110_000, 50_000));
}
