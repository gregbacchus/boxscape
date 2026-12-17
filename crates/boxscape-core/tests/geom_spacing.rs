//! Even spacing of connector ends along a side (contracts/anchors-and-spacing.md A3 to A5).
//! Expected values hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::spacing::{
    EndRole, SpacedEnd, assign, coincident, default_side, spaced_fractions,
};
use boxscape_core::model::connector::Side;

#[test]
fn one_end_lands_at_the_midpoint() {
    assert_eq!(spaced_fractions(&[], 1), vec![500]);
}

#[test]
fn n_ends_sit_at_i_over_n_plus_one() {
    assert_eq!(spaced_fractions(&[], 3), vec![250, 500, 750]);
}

#[test]
fn eight_ends_round_half_away_from_zero() {
    // round(1000 i / 9): 111.1 222.2 333.3 444.4 555.5(5) 666.6(6) 777.7(7) 888.8(8)
    assert_eq!(
        spaced_fractions(&[], 8),
        vec![111, 222, 333, 444, 556, 667, 778, 889]
    );
}

#[test]
fn zero_ends_need_no_positions() {
    assert!(spaced_fractions(&[500], 0).is_empty());
}

#[test]
fn an_explicit_end_splits_the_side_into_intervals() {
    // [0,500] and [500,1000]: one end each at the middle of its interval.
    assert_eq!(spaced_fractions(&[500], 2), vec![250, 750]);
}

#[test]
fn equal_remainders_go_to_the_lower_interval() {
    // quotas 0.5 and 0.5: the single end goes to [0,500].
    assert_eq!(spaced_fractions(&[500], 1), vec![250]);
}

#[test]
fn largest_remainder_apportions_unequal_intervals() {
    // lengths 100, 900; quotas 0.3, 2.7 -> floors 0, 2; the extra goes to remainder 700.
    // three ends in [100, 1000]: 100 + round(900 i / 4) = 325, 550, 775.
    assert_eq!(spaced_fractions(&[100], 3), vec![325, 550, 775]);
}

#[test]
fn zero_length_intervals_get_no_ends() {
    assert_eq!(spaced_fractions(&[0, 1000], 2), vec![333, 667]);
}

#[test]
fn three_intervals_with_a_tie() {
    // lengths 250, 500, 250; quotas 0.5, 1, 0.5; the second extra goes to the lower tie.
    assert_eq!(spaced_fractions(&[250, 750], 2), vec![125, 500]);
}

fn end(along: i64, connector: &'static str, role: EndRole) -> SpacedEnd<'static> {
    SpacedEnd {
        along,
        connector,
        role,
    }
}

#[test]
fn ends_are_ordered_by_the_other_end_then_connector_then_start_before_end() {
    let ends = [
        end(300, "b", EndRole::Start),
        end(100, "a", EndRole::End),
        end(100, "a", EndRole::Start),
    ];
    assert_eq!(assign(&[], &ends), vec![750, 500, 250]);
}

#[test]
fn assignment_does_not_depend_on_declaration_order() {
    let a = end(300, "b", EndRole::Start);
    let b = end(100, "a", EndRole::End);
    let c = end(100, "a", EndRole::Start);
    let forward = assign(&[], &[a, b, c]);
    let backward = assign(&[], &[c, b, a]);
    assert_eq!(forward, vec![750, 500, 250]);
    assert_eq!(backward, vec![250, 500, 750]);
}

#[test]
fn ties_fall_to_connector_id() {
    let ends = [end(0, "z", EndRole::Start), end(0, "a", EndRole::Start)];
    assert_eq!(assign(&[], &ends), vec![667, 333]);
}

#[test]
fn mixed_explicit_and_spaced_ends() {
    // explicit right@0.5 leaves [0,500] and [500,1000]; two spaced ends take one each.
    let ends = [end(10, "a", EndRole::Start), end(20, "b", EndRole::Start)];
    assert_eq!(assign(&[500], &ends), vec![250, 750]);
}

#[test]
fn the_default_side_follows_the_dominant_axis() {
    assert_eq!(default_side(10_000, 2_000), Side::Right);
    assert_eq!(default_side(-10_000, 2_000), Side::Left);
    assert_eq!(default_side(2_000, 10_000), Side::Bottom);
    assert_eq!(default_side(2_000, -10_000), Side::Top);
}

#[test]
fn default_side_ties_resolve_right_bottom_left_top() {
    assert_eq!(default_side(5_000, 5_000), Side::Right);
    assert_eq!(default_side(5_000, -5_000), Side::Right);
    assert_eq!(default_side(-5_000, 5_000), Side::Bottom);
    assert_eq!(default_side(-5_000, -5_000), Side::Left);
    assert_eq!(default_side(0, 0), Side::Right);
}

#[test]
fn points_within_half_a_unit_coincide() {
    assert!(coincident([10_000, 10_000], [10_500, 10_000]));
    assert!(!coincident([10_000, 10_000], [10_501, 10_000]));
    assert!(coincident([10_000, 10_000], [10_000, 10_000]));
}
