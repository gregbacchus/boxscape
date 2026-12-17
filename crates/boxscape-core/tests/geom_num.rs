//! Numerics for geometry resolution (contracts/numerics-and-text.md N1 to N4).

use boxscape_core::geom::num::{
    self, ALIGNED_TOLERANCE, CANVAS_MARGIN_DEFAULT, CYLINDER_CAP_DIV, INV_SQRT2, JUMP_SIZE_DEFAULT,
    LINE_HEIGHT_DEFAULT, Overflow, RANGE_LIMIT, ROUNDING_POINTS, ROUTE_STUB_DEFAULT,
};
use boxscape_core::value::Num;

fn n(t: i64) -> Num {
    Num::from_thousandths(t)
}

#[test]
fn named_constants_have_the_contract_values() {
    assert_eq!(RANGE_LIMIT, 1_000_000_000);
    assert_eq!(INV_SQRT2, 707_107);
    assert_eq!(LINE_HEIGHT_DEFAULT, 1250);
    assert_eq!(ROUTE_STUB_DEFAULT, 16_000);
    assert_eq!(JUMP_SIZE_DEFAULT, 6000);
    assert_eq!(CANVAS_MARGIN_DEFAULT, 16_000);
    assert_eq!(CYLINDER_CAP_DIV, 6);
    assert_eq!(ALIGNED_TOLERANCE, 500);
}

#[test]
fn rounding_point_table_lists_every_contract_id() {
    let ids: Vec<&str> = ROUNDING_POINTS.iter().map(|p| p.id).collect();
    assert_eq!(
        ids,
        [
            "P-pct",
            "P-div",
            "P-mid",
            "P-frac",
            "P-text",
            "P-spacing",
            "P-scale",
            "P-sqrt"
        ]
    );
    assert!(ROUNDING_POINTS.iter().all(|p| !p.description.is_empty()));
}

#[test]
fn range_is_checked_both_ways() {
    assert_eq!(num::check(i128::from(RANGE_LIMIT)), Ok(n(RANGE_LIMIT)));
    assert_eq!(num::check(-i128::from(RANGE_LIMIT)), Ok(n(-RANGE_LIMIT)));
    assert_eq!(num::check(i128::from(RANGE_LIMIT) + 1), Err(Overflow));
    assert_eq!(num::check(-i128::from(RANGE_LIMIT) - 1), Err(Overflow));
    assert_eq!(num::check(i128::MAX), Err(Overflow));
}

#[test]
fn add_and_sub_are_range_checked() {
    assert_eq!(num::add(n(1500), n(2500)), Ok(n(4000)));
    assert_eq!(num::sub(n(1500), n(2500)), Ok(n(-1000)));
    assert_eq!(num::add(n(RANGE_LIMIT), n(1)), Err(Overflow));
    assert_eq!(num::sub(n(-RANGE_LIMIT), n(1)), Err(Overflow));
}

#[test]
fn division_rounds_half_away_from_zero() {
    assert_eq!(num::div_round(n(5), 2), Ok(n(3)));
    assert_eq!(num::div_round(n(-5), 2), Ok(n(-3)));
    assert_eq!(num::div_round(n(4), 3), Ok(n(1)));
    assert_eq!(num::div_round(n(-4), 3), Ok(n(-1)));
    assert_eq!(num::div_round(n(1000), 3), Ok(n(333)));
    assert_eq!(num::div_round(n(2000), 3), Ok(n(667)));
}

#[test]
fn midpoint_rounds_half_away_from_zero() {
    assert_eq!(num::mid(n(0), n(1001)), Ok(n(501)));
    assert_eq!(num::mid(n(0), n(-1001)), Ok(n(-501)));
    assert_eq!(num::mid(n(1000), n(3000)), Ok(n(2000)));
}

#[test]
fn proportion_rounds_once_at_the_end() {
    // round(length * f / 1000) with f in thousandths (P-frac)
    assert_eq!(num::mul_div_round(n(100_000), 300, 1000), Ok(n(30_000)));
    assert_eq!(num::mul_div_round(n(1), 500, 1000), Ok(n(1)));
    assert_eq!(num::mul_div_round(n(-1), 500, 1000), Ok(n(-1)));
    assert_eq!(num::mul_div_round(n(1), 499, 1000), Ok(n(0)));
    // a product beyond i64 still computes in 128 bits
    assert_eq!(
        num::mul_div_round(n(RANGE_LIMIT), 1_000_000_000, 1_000_000_000),
        Ok(n(RANGE_LIMIT))
    );
}

#[test]
fn proportion_overflow_is_reported() {
    assert_eq!(
        num::mul_div_round(n(RANGE_LIMIT), 2000, 1000),
        Err(Overflow)
    );
}

#[test]
fn percent_uses_thousandths_of_a_percent() {
    // 12.5% of 200 du = 25 du
    assert_eq!(num::percent(n(200_000), n(12_500)), Ok(n(25_000)));
    assert_eq!(num::percent(n(1), n(50_000)), Ok(n(1)));
}

#[test]
fn isqrt_is_exact() {
    assert_eq!(num::isqrt(0), 0);
    assert_eq!(num::isqrt(1), 1);
    assert_eq!(num::isqrt(15), 3);
    assert_eq!(num::isqrt(16), 4);
    assert_eq!(num::isqrt(17), 4);
    assert_eq!(num::isqrt(10u128.pow(36)), 10u128.pow(18));
    assert_eq!(num::isqrt(10u128.pow(36) - 1), 10u128.pow(18) - 1);
    assert_eq!(num::isqrt(u128::MAX), u128::from(u64::MAX));
}

#[test]
fn round_sqrt_rounds_to_nearest_halves_up() {
    assert_eq!(num::round_sqrt(2, 1), 1); // 1.414
    assert_eq!(num::round_sqrt(3, 1), 2); // 1.732
    assert_eq!(num::round_sqrt(9, 4), 2); // 1.5 rounds up
    assert_eq!(num::round_sqrt(0, 7), 0);
    assert_eq!(num::round_sqrt(1, 2), 1); // 0.707
    assert_eq!(num::round_sqrt(1, 5), 0); // 0.447
    assert_eq!(num::round_sqrt(10u128.pow(12), 2), 707_107);
}

#[test]
fn ellipse_height_matches_the_contract_formula() {
    // a = 100 du, b = 50 du, dx = 60 du: y = b * sqrt(1 - 0.36) = 40 du
    let (a, b, dx) = (100_000u128, 50_000u128, 60_000u128);
    let y = num::round_sqrt(b * b * (a * a - dx * dx), a * a);
    assert_eq!(y, 40_000);
    // at the extremes
    assert_eq!(num::round_sqrt(b * b * (a * a), a * a), 50_000);
    assert_eq!(num::round_sqrt(0, a * a), 0);
}
