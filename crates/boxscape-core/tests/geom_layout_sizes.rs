//! Size resolution: fixed, fit, auto, percent, min/max, fill (contracts/layout.md L2, L3).
//! All expected numbers are derived by hand; see the comments.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

#[test]
fn fixed_size_and_position() {
    let g = geo("elements:\n  a:\n    type: box\n    at: [10, 20]\n    size: [100, 40]\n");
    assert_eq!(bx(&g, "a"), (10_000, 20_000, 100_000, 40_000));
    assert_eq!(abs(&g, "a"), (10_000, 20_000, 100_000, 40_000));
}

#[test]
fn fit_wraps_the_text_and_padding() {
    // "abcd" at size 10 mono: 4 x 6 = 24 wide, 12.5 high; padding 5 on every side -> 34 x 22.5.
    let g = geo("elements:\n  a:\n    type: box\n    text: abcd\n    style:\n      padding: 5\n");
    assert_eq!(bx(&g, "a"), (0, 0, 34_000, 22_500));
}

#[test]
fn auto_behaves_as_fit() {
    let g = geo("elements:\n  a:\n    type: box\n    text: abcd\n    size: [auto, auto]\n");
    assert_eq!(bx(&g, "a"), (0, 0, 24_000, 12_500));
}

#[test]
fn a_box_without_text_or_size_is_empty() {
    let g = geo("elements:\n  a:\n    type: box\n");
    assert_eq!(bx(&g, "a"), (0, 0, 0, 0));
}

#[test]
fn percent_is_of_the_parent_content_box() {
    // content box 200-2x10 by 100-2x10 = 180 x 80; 50% -> 90 x 40
    let g = geo("elements:
  c:
    type: container
    padding: 10
    size: [200, 100]
    children:
      a:
        type: box
        size: [\"50%\", \"50%\"]
");
    assert_eq!(bx(&g, "a"), (0, 0, 90_000, 40_000));
    assert_eq!(abs(&g, "a"), (10_000, 10_000, 90_000, 40_000));
}

#[test]
fn a_percent_rounds_half_away_from_zero_once() {
    // content 33.333 wide (size 33.333, no padding): 50% = 16.6665 -> 16.667
    let g = geo("elements:
  c:
    type: container
    size: [33.333, 10]
    children:
      a:
        type: box
        size: [\"50%\", 1]
");
    assert_eq!(bx(&g, "a").2, 16_667);
}

#[test]
fn a_fit_container_wraps_children_padding_and_explicit_children() {
    // a: 0..30 x 0..20; b at (50, 10) 40 x 10 -> extent 90 x 20; padding 10 -> 110 x 40
    let g = geo("elements:
  c:
    type: container
    padding: 10
    children:
      a:
        type: box
        at: [0, 0]
        size: [30, 20]
      b:
        type: box
        at: [50, 10]
        size: [40, 10]
");
    assert_eq!(bx(&g, "c"), (0, 0, 110_000, 40_000));
}

#[test]
fn min_and_max_clamp_last() {
    let g = geo("elements:
  big:
    type: box
    size: [100, 100]
    max-size: [60, 1000]
  small:
    type: box
    size: [10, 10]
    min-size: [25, 0]
");
    assert_eq!(bx(&g, "big").2, 60_000);
    assert_eq!(bx(&g, "big").3, 100_000);
    assert_eq!(bx(&g, "small").2, 25_000);
}

const ROW: &str = "elements:
  c:
    type: container
    size: [100, 20]
    layout:
      mode: stack
";

#[test]
fn fill_children_share_with_floor_and_the_remainder_goes_to_the_first() {
    // 100000 / 3 = 33333 remainder 1 -> 33.334, 33.333, 33.333 (ids a, b, d in order)
    let g = geo(&format!(
        "{ROW}    children:
      a:
        type: box
        size: [fill, 20]
      b:
        type: box
        size: [fill, 20]
      d:
        type: box
        size: [fill, 20]
"
    ));
    assert_eq!(bx(&g, "a"), (0, 0, 33_334, 20_000));
    assert_eq!(bx(&g, "b"), (33_334, 0, 33_333, 20_000));
    assert_eq!(bx(&g, "d"), (66_667, 0, 33_333, 20_000));
}

#[test]
fn fill_takes_what_fixed_children_and_gaps_leave() {
    // 100 - 20 (fixed) - 2 gaps of 10 = 60 -> 30 each
    let g = geo("elements:
  c:
    type: container
    size: [100, 20]
    layout:
      mode: stack
      gap: 10
    children:
      a:
        type: box
        size: [20, 20]
      b:
        type: box
        size: [fill, 20]
      d:
        type: box
        size: [fill, 20]
");
    assert_eq!(bx(&g, "b"), (30_000, 0, 30_000, 20_000));
    assert_eq!(bx(&g, "d"), (70_000, 0, 30_000, 20_000));
}

#[test]
fn a_fill_child_over_its_max_is_frozen_and_the_rest_is_reshared() {
    // a is capped at 20; the other two share 80 -> 40 each
    let g = geo(&format!(
        "{ROW}    children:
      a:
        type: box
        size: [fill, 20]
        max-size: [20, 100]
      b:
        type: box
        size: [fill, 20]
      d:
        type: box
        size: [fill, 20]
"
    ));
    assert_eq!(bx(&g, "a").2, 20_000);
    assert_eq!(bx(&g, "b"), (20_000, 0, 40_000, 20_000));
    assert_eq!(bx(&g, "d"), (60_000, 0, 40_000, 20_000));
}

#[test]
fn a_fill_child_under_its_min_is_frozen_and_the_rest_is_reshared() {
    // a needs 50; the other two share 50 -> 25 each
    let g = geo(&format!(
        "{ROW}    children:
      a:
        type: box
        size: [fill, 20]
        min-size: [50, 0]
      b:
        type: box
        size: [fill, 20]
      d:
        type: box
        size: [fill, 20]
"
    ));
    assert_eq!(bx(&g, "a").2, 50_000);
    assert_eq!(bx(&g, "b").2, 25_000);
    assert_eq!(bx(&g, "d").2, 25_000);
}

#[test]
fn negative_available_space_gives_fill_children_their_minimum() {
    // 50 wide with 40 + 40 fixed: available is -30
    let g = geo("elements:
  c:
    type: container
    size: [50, 20]
    layout:
      mode: stack
    children:
      a:
        type: box
        size: [40, 20]
      b:
        type: box
        size: [40, 20]
      d:
        type: box
        size: [fill, 20]
        min-size: [5, 0]
      e:
        type: box
        size: [fill, 20]
");
    assert_eq!(bx(&g, "d").2, 5_000);
    assert_eq!(bx(&g, "e").2, 0);
}
