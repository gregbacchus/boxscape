//! Straight and curve routes (contracts/routes-and-jumps.md R5). Hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::route::{curve, curve_point};
use boxscape_core::model::connector::Side::{Left, Right};

#[test]
fn control_points_sit_a_quarter_of_the_manhattan_distance_out() {
    // d = round((100 + 40) / 4) = 35
    let c = curve([0, 0], Right, [100_000, 40_000], Left);
    assert_eq!(
        c,
        [[0, 0], [35_000, 0], [65_000, 40_000], [100_000, 40_000]]
    );
}

#[test]
fn the_control_distance_rounds_half_away_from_zero() {
    // d = round(100.002 / 4) = round(25.0005) = 25.001
    let c = curve([0, 0], Right, [100_002, 0], Left);
    assert_eq!(c[1], [25_001, 0]);
}

#[test]
fn a_point_on_the_curve_is_exact_then_rounded_once() {
    let c = curve([0, 0], Right, [100_000, 40_000], Left);
    assert_eq!(curve_point(&c, 0), [0, 0]);
    assert_eq!(curve_point(&c, 1000), [100_000, 40_000]);
    assert_eq!(curve_point(&c, 500), [50_000, 20_000]);
    // x = (421875000 * 35000 + 140625000 * 65000 + 15625000 * 100000) / 1e9 = 25468.75
    assert_eq!(curve_point(&c, 250), [25_469, 6_250]);
}
