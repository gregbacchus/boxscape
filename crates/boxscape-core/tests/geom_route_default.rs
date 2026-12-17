//! Default elbow routes (contracts/routes-and-jumps.md R1, R2). Hand-derived; stub = 16 du.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::route::{elbow, simplify};
use boxscape_core::model::connector::Side::{Bottom, Left, Right, Top};

const STUB: i64 = 16_000;

fn du(p: [f64; 2]) -> [i64; 2] {
    [
        (p[0] * 1000.0).round() as i64,
        (p[1] * 1000.0).round() as i64,
    ]
}

fn route(
    s: [f64; 2],
    ds: boxscape_core::model::connector::Side,
    e: [f64; 2],
    de: boxscape_core::model::connector::Side,
) -> Vec<[i64; 2]> {
    elbow(du(s), ds, du(e), de, STUB)
}

fn pts(v: &[[f64; 2]]) -> Vec<[i64; 2]> {
    v.iter().map(|p| du(*p)).collect()
}

#[test]
fn aligned_opposite_ends_make_one_straight_segment() {
    assert_eq!(
        route([0.0, 0.0], Right, [100.0, 0.0], Left),
        pts(&[[0.0, 0.0], [100.0, 0.0]])
    );
    // within 500 thousandths counts as aligned
    assert_eq!(
        route([0.0, 0.0], Right, [100.0, 0.4], Left),
        pts(&[[0.0, 0.0], [100.0, 0.4]])
    );
}

#[test]
fn facing_ends_make_a_z_through_the_midpoint() {
    assert_eq!(
        route([0.0, 0.0], Right, [100.0, 40.0], Left),
        pts(&[[0.0, 0.0], [50.0, 0.0], [50.0, 40.0], [100.0, 40.0]])
    );
    assert_eq!(
        route([0.0, 0.0], Bottom, [30.0, 100.0], Top),
        pts(&[[0.0, 0.0], [0.0, 50.0], [30.0, 50.0], [30.0, 100.0]])
    );
    assert_eq!(
        route([100.0, 0.0], Left, [0.0, 40.0], Right),
        pts(&[[100.0, 0.0], [50.0, 0.0], [50.0, 40.0], [0.0, 40.0]])
    );
}

#[test]
fn the_z_midpoint_rounds_half_away_from_zero() {
    // (0 + 100.001) / 2 = 50.0005 -> 50.001
    assert_eq!(
        route([0.0, 0.0], Right, [100.001, 40.0], Left),
        pts(&[[0.0, 0.0], [50.001, 0.0], [50.001, 40.0], [100.001, 40.0]])
    );
}

#[test]
fn same_direction_makes_a_u_past_the_farther_end() {
    assert_eq!(
        route([0.0, 0.0], Right, [100.0, 40.0], Right),
        pts(&[[0.0, 0.0], [116.0, 0.0], [116.0, 40.0], [100.0, 40.0]])
    );
    assert_eq!(
        route([0.0, 0.0], Left, [-100.0, 40.0], Left),
        pts(&[[0.0, 0.0], [-116.0, 0.0], [-116.0, 40.0], [-100.0, 40.0]])
    );
    assert_eq!(
        route([0.0, 0.0], Bottom, [40.0, 100.0], Bottom),
        pts(&[[0.0, 0.0], [0.0, 116.0], [40.0, 116.0], [40.0, 100.0]])
    );
    assert_eq!(
        route([0.0, 100.0], Top, [40.0, 0.0], Top),
        pts(&[[0.0, 100.0], [0.0, -16.0], [40.0, -16.0], [40.0, 0.0]])
    );
}

#[test]
fn perpendicular_ends_with_a_corner_ahead_of_both_make_an_l() {
    assert_eq!(
        route([0.0, 0.0], Right, [100.0, 60.0], Top),
        pts(&[[0.0, 0.0], [100.0, 0.0], [100.0, 60.0]])
    );
    assert_eq!(
        route([0.0, 0.0], Bottom, [60.0, 100.0], Left),
        pts(&[[0.0, 0.0], [0.0, 100.0], [60.0, 100.0]])
    );
}

#[test]
fn perpendicular_ends_otherwise_take_four_segments() {
    // C = (-50, 0) is behind S, so S -> A -> K -> B -> E with A = (16, 0), B = (-50, 44).
    assert_eq!(
        route([0.0, 0.0], Right, [-50.0, 60.0], Top),
        pts(&[
            [0.0, 0.0],
            [16.0, 0.0],
            [16.0, 44.0],
            [-50.0, 44.0],
            [-50.0, 60.0]
        ])
    );
}

#[test]
fn opposite_ends_with_the_target_behind_take_five_segments() {
    // lane L = round((0 + 40) / 2) = 20
    assert_eq!(
        route([100.0, 0.0], Right, [0.0, 40.0], Left),
        pts(&[
            [100.0, 0.0],
            [116.0, 0.0],
            [116.0, 20.0],
            [-16.0, 20.0],
            [-16.0, 40.0],
            [0.0, 40.0]
        ])
    );
    assert_eq!(
        route([0.0, 100.0], Bottom, [40.0, 0.0], Top),
        pts(&[
            [0.0, 100.0],
            [0.0, 116.0],
            [20.0, 116.0],
            [20.0, -16.0],
            [40.0, -16.0],
            [40.0, 0.0]
        ])
    );
}

#[test]
fn the_behind_lane_clears_by_one_stub_when_the_ends_share_a_line() {
    assert_eq!(
        route([100.0, 0.0], Right, [0.0, 0.0], Left),
        pts(&[
            [100.0, 0.0],
            [116.0, 0.0],
            [116.0, 16.0],
            [-16.0, 16.0],
            [-16.0, 0.0],
            [0.0, 0.0]
        ])
    );
}

#[test]
fn zero_length_segments_vanish_and_collinear_ones_merge() {
    assert_eq!(
        simplify(&pts(&[
            [0.0, 0.0],
            [0.0, 0.0],
            [10.0, 0.0],
            [20.0, 0.0],
            [20.0, 5.0]
        ])),
        pts(&[[0.0, 0.0], [20.0, 0.0], [20.0, 5.0]])
    );
}

#[test]
fn a_route_depends_only_on_its_two_ends() {
    let a = route([0.0, 0.0], Right, [100.0, 40.0], Left);
    let b = route([0.0, 0.0], Right, [100.0, 40.0], Left);
    assert_eq!(a, b);
}
