//! Element anchors: which point of an element sits at `at` (feature 005, contracts/element-anchor.md).
//! Every expected number is derived by hand from the contract; units are thousandths in `bx`/`abs`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;
use proptest::prelude::*;

fn one(anchor: &str, size: &str, at: &str) -> (i64, i64, i64, i64) {
    let anchor = if anchor.is_empty() {
        String::new()
    } else {
        format!("    anchor: {anchor}\n")
    };
    let g = geo_raw(&format!(
        "elements:\n  a:\n    type: box\n    at: {at}\n{anchor}    size: {size}\n"
    ));
    bx(&g, "a")
}

#[test]
fn the_nine_anchor_points_of_a_160_by_40_box_at_100_100() {
    // x = 100 - {0, 80, 160}; y = 100 - {0, 20, 40}  (contract A2 table).
    let cases = [
        ("[start, start]", (100, 100)),
        ("[center, start]", (20, 100)),
        ("[end, start]", (-60, 100)),
        ("[start, center]", (100, 80)),
        ("[center, center]", (20, 80)),
        ("[end, center]", (-60, 80)),
        ("[start, end]", (100, 60)),
        ("[center, end]", (20, 60)),
        ("[end, end]", (-60, 60)),
    ];
    for (anchor, (x, y)) in cases {
        let b = one(anchor, "[160, 40]", "[100, 100]");
        assert_eq!(b, (du(x as f64), du(y as f64), 160_000, 40_000), "{anchor}");
    }
}

#[test]
fn no_anchor_means_center_center() {
    assert_eq!(
        one("", "[160, 40]", "[100, 100]"),
        (20_000, 80_000, 160_000, 40_000)
    );
}

#[test]
fn odd_sizes_center_with_exact_halves() {
    // 161 x 41: half is 80.5 and 20.5, both exact thousandths.
    assert_eq!(
        one("", "[161, 41]", "[100, 100]"),
        (19_500, 79_500, 161_000, 41_000)
    );
}

#[test]
fn an_odd_thousandth_rounds_half_away_from_zero() {
    // size 0.001: half is 0.5 thousandth, which rounds to 1 -> x = 10 - 0.001 = 9.999.
    assert_eq!(one("", "[0.001, 0.003]", "[10, 10]"), (9_999, 9_998, 1, 3));
}

#[test]
fn fractional_at_is_the_anchor_coordinate() {
    assert_eq!(
        one("", "[10, 10]", "[10.5, 20.25]"),
        (5_500, 15_250, 10_000, 10_000)
    );
}

#[test]
fn percent_at_is_the_anchor_coordinate_in_the_parent_content_box() {
    // Content box 200 x 100; 50% = (100, 50); child 40 x 20 centered -> (80, 40).
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    size: [200, 100]\n    children:\n      a:\n        type: box\n        at: [\"50%\", \"50%\"]\n        size: [40, 20]\n",
    );
    assert_eq!(bx(&g, "a"), (80_000, 40_000, 40_000, 20_000));
}

#[test]
fn relative_at_is_the_anchor_coordinate() {
    // b.at = (a.right + 8, a.bottom) = (108, 40); b is 20 x 10, centered -> (98, 35).
    let g = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [start, start]\n    size: [100, 40]\n  b:\n    type: box\n    at: [a.right + 8, a.bottom]\n    size: [20, 10]\n",
    );
    assert_eq!(bx(&g, "b"), (98_000, 35_000, 20_000, 10_000));
}

#[test]
fn nested_positions_add_up() {
    // c at (200, 200) start, 100 x 100; child at (50, 50) centered 20 x 20 -> local (40, 40), abs (240, 240).
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [200, 200]\n    anchor: [start, start]\n    size: [100, 100]\n    children:\n      x:\n        type: box\n        at: [50, 50]\n        size: [20, 20]\n",
    );
    assert_eq!(bx(&g, "x"), (40_000, 40_000, 20_000, 20_000));
    assert_eq!(abs(&g, "x"), (240_000, 240_000, 20_000, 20_000));
}

#[test]
fn text_elements_and_containers_anchor_too() {
    // "ab" is 12 x 12.5. Centered at (100, 100): (94, 93.75). End/end: (88, 87.5).
    let g = geo_raw(
        "elements:\n  t:\n    type: text\n    text: ab\n    at: [100, 100]\n  u:\n    type: text\n    text: ab\n    at: [100, 100]\n    anchor: [end, end]\n  c:\n    type: container\n    at: [100, 100]\n    size: [100, 60]\n",
    );
    assert_eq!(bx(&g, "t"), (94_000, 93_750, 12_000, 12_500));
    assert_eq!(bx(&g, "u"), (88_000, 87_500, 12_000, 12_500));
    assert_eq!(bx(&g, "c"), (50_000, 70_000, 100_000, 60_000));
}

#[test]
fn the_anchor_uses_the_size_after_min_and_max() {
    // size 10 grows to min 20; centered at (100, 100) -> (90, 90).
    let g = geo_raw(
        "elements:\n  a:\n    type: box\n    at: [100, 100]\n    size: [10, 10]\n    min-size: [20, 20]\n",
    );
    assert_eq!(bx(&g, "a"), (90_000, 90_000, 20_000, 20_000));
}

#[test]
fn a_relative_size_is_measured_from_the_at_coordinate() {
    // b: left edge at 100. a: at x = 10; width = b.left - 10 = 90 whatever the anchor.
    let doc = |anchor: &str| {
        format!(
            "elements:\n  b:\n    type: box\n    at: [100, 0]\n    anchor: [start, start]\n    size: [10, 10]\n  a:\n    type: box\n    at: [10, 10]\n{anchor}    size: [b.left, 20]\n"
        )
    };
    let g = geo_raw(&doc("    anchor: [start, start]\n"));
    assert_eq!(bx(&g, "a"), (10_000, 10_000, 90_000, 20_000));
    let g = geo_raw(&doc(""));
    // Center: x = 10 - 45 = -35, y = 10 - 10 = 0.
    assert_eq!(bx(&g, "a"), (-35_000, 0, 90_000, 20_000));
    let g = geo_raw(&doc("    anchor: [end, start]\n"));
    assert_eq!(bx(&g, "a"), (-80_000, 10_000, 90_000, 20_000));
}

#[test]
fn in_a_none_container_an_element_with_no_at_puts_its_anchor_at_the_origin() {
    // Local boxes: a (-50, -20), b (0, 0), c (-100, -40), each 100 x 40. Bounds x -100..100, y -40..40,
    // so the container is 200 x 80 and pans by (100, 40): content-box positions a (50, 20), b (100, 40), c (0, 0).
    let g = geo_raw(
        "elements:\n  k:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    layout:\n      mode: none\n    children:\n      a:\n        type: box\n        size: [100, 40]\n      b:\n        type: box\n        anchor: [start, start]\n        size: [100, 40]\n      c:\n        type: box\n        anchor: [end, end]\n        size: [100, 40]\n",
    );
    assert_eq!(bx(&g, "k"), (0, 0, 200_000, 80_000));
    assert_eq!(bx(&g, "a"), (50_000, 20_000, 100_000, 40_000));
    assert_eq!(bx(&g, "b"), (100_000, 40_000, 100_000, 40_000));
    assert_eq!(bx(&g, "c"), (0, 0, 100_000, 40_000));
}

#[test]
fn containers_and_the_root_flow_their_children_by_default() {
    // No layout: flow, row, gap 0. a (30 x 10) then b (20 x 10); the explicit one is outside the flow.
    let g = geo_raw(
        "elements:\n  a:\n    type: box\n    size: [30, 10]\n  b:\n    type: box\n    size: [20, 10]\n  e:\n    type: box\n    at: [100, 100]\n    anchor: [start, start]\n    size: [5, 5]\n  c:\n    type: container\n    children:\n      x:\n        type: box\n        size: [30, 10]\n      y:\n        type: box\n        size: [20, 10]\n",
    );
    assert_eq!(bx(&g, "a"), (0, 0, 30_000, 10_000));
    assert_eq!(bx(&g, "b"), (30_000, 0, 20_000, 10_000));
    assert_eq!(bx(&g, "e"), (100_000, 100_000, 5_000, 5_000));
    assert_eq!(bx(&g, "c").0, 50_000);
    assert_eq!(bx(&g, "x"), (0, 0, 30_000, 10_000));
    assert_eq!(bx(&g, "y"), (30_000, 0, 20_000, 10_000));
}

#[test]
fn stack_flow_and_grid_children_ignore_the_anchor() {
    for mode in ["stack", "flow"] {
        let body = |anchor: &str| {
            format!(
                "elements:\n  c:\n    type: container\n    layout:\n      mode: {mode}\n    children:\n      a:\n        type: box\n        size: [30, 10]\n{anchor}      b:\n        type: box\n        size: [30, 10]\n"
            )
        };
        let plain = geo_raw(&body(""));
        let anchored = geo_raw(&body("        anchor: [end, end]\n"));
        assert_eq!(bx(&plain, "a"), bx(&anchored, "a"), "{mode}");
        assert_eq!(bx(&plain, "b"), bx(&anchored, "b"), "{mode}");
        assert_eq!(bx(&plain, "a"), (0, 0, 30_000, 10_000), "{mode}");
    }
    let body = |anchor: &str| {
        format!(
            "elements:\n  c:\n    type: container\n    layout:\n      mode: grid\n      columns: 2\n    children:\n      a:\n        type: box\n        size: [30, 10]\n{anchor}      b:\n        type: box\n        size: [30, 10]\n"
        )
    };
    assert_eq!(
        bx(&geo_raw(&body("")), "a"),
        bx(&geo_raw(&body("        anchor: [end, end]\n")), "a")
    );
}

#[test]
fn a_centered_child_with_no_at_hangs_out_of_a_fixed_size_container() {
    let r = resolution_raw(
        "elements:\n  c:\n    type: container\n    size: [100, 100]\n    layout:\n      mode: none\n    children:\n      a:\n        type: box\n        size: [20, 20]\n",
    );
    assert!(r.geometry.is_some());
    assert!(
        r.diagnostics.iter().any(|d| d.code == "layout.overflow"),
        "{:?}",
        r.diagnostics
    );
}

fn thousandths(t: i64) -> String {
    let (sign, a) = if t < 0 { ("-", -t) } else { ("", t) };
    format!("{sign}{}.{:03}", a / 1000, a % 1000)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// The anchor point of the resolved box equals `at`, exactly, for every combination (INV-D1).
    #[test]
    fn the_anchor_point_is_at(
        w in 0i64..400_000, h in 0i64..400_000,
        ax in -500_000i64..500_000, ay in -500_000i64..500_000,
        hi in 0usize..3, vi in 0usize..3,
    ) {
        let names = ["start", "center", "end"];
        let g = geo_raw(&format!(
            "elements:\n  a:\n    type: box\n    at: [{}, {}]\n    anchor: [{}, {}]\n    size: [{}, {}]\n",
            thousandths(ax), thousandths(ay), names[hi], names[vi], thousandths(w), thousandths(h)
        ));
        let (x, y, bw, bh) = bx(&g, "a");
        prop_assert_eq!((bw, bh), (w, h));
        // Independent oracle: offset 0, half (half away from zero, sizes are non-negative), or all.
        let off = |i: usize, s: i64| match i { 0 => 0, 1 => (s + 1) / 2, _ => s };
        prop_assert_eq!(x + off(hi, w), ax);
        prop_assert_eq!(y + off(vi, h), ay);
    }
}
