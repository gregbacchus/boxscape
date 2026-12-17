//! Panning containers: a `fit` axis wraps the tight bounds of its content, and the container's local
//! origin moves so negative coordinates fit (feature 005, contracts/panning.md). Every expected number
//! is derived by hand from the contract.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;
use proptest::prelude::*;

/// A container `c` at (100, 100), top-left anchored, holding the given child YAML (indented 6).
fn container(children: &str) -> String {
    format!(
        "elements:\n  c:\n    type: container\n    at: [100, 100]\n    anchor: [start, start]\n    children:\n{children}"
    )
}

fn child(id: &str, at: &str, size: &str) -> String {
    format!(
        "      {id}:\n        type: box\n        at: {at}\n        anchor: [start, start]\n        size: {size}\n"
    )
}

fn origin(g: &boxscape_core::geom::result::ResolvedGeometry, id: &str) -> (i64, i64) {
    let p = g.elements[id].origin.expect("a container publishes origin");
    (p.x.thousandths(), p.y.thousandths())
}

#[test]
fn the_container_wraps_the_tight_bounds_of_its_children() {
    // x: lo 10, hi 70 -> 60, pan -10.  y: lo 20, hi 60 -> 40, pan -20.
    let g = geo_raw(&container(&format!(
        "{}{}",
        child("a", "[10, 20]", "[30, 10]"),
        child("b", "[50, 40]", "[20, 20]")
    )));
    assert_eq!(bx(&g, "c"), (100_000, 100_000, 60_000, 40_000));
    assert_eq!(bx(&g, "a"), (0, 0, 30_000, 10_000));
    assert_eq!(bx(&g, "b"), (40_000, 20_000, 20_000, 20_000));
    assert_eq!(abs(&g, "b"), (140_000, 120_000, 20_000, 20_000));
    assert_eq!(origin(&g, "c"), (90_000, 80_000));
}

#[test]
fn a_child_at_negative_coordinates_pans_the_container() {
    let base = format!(
        "{}{}",
        child("a", "[10, 20]", "[30, 10]"),
        child("b", "[50, 40]", "[20, 20]")
    );
    let g1 = geo_raw(&container(&base));
    let g2 = geo_raw(&container(&format!(
        "{base}{}",
        child("z", "[-50, 20]", "[10, 10]")
    )));
    // lo -50, hi 70 -> width 120, pan 50.
    assert_eq!(bx(&g2, "c"), (100_000, 100_000, 120_000, 40_000));
    assert_eq!(bx(&g2, "z"), (0, 0, 10_000, 10_000));
    assert_eq!(bx(&g2, "a").0, 60_000);
    assert_eq!(origin(&g2, "c").0, 150_000);
    // The offset between the other two children does not change (P6).
    let d = |g| abs(g, "b").0 - abs(g, "a").0;
    assert_eq!(d(&g1), d(&g2));
    assert_eq!(d(&g2), 40_000);
}

#[test]
fn a_far_from_origin_child_does_not_leave_empty_space() {
    let g = geo_raw(&container(&child("a", "[1000, 500]", "[10, 10]")));
    assert_eq!(bx(&g, "c"), (100_000, 100_000, 10_000, 10_000));
    assert_eq!(bx(&g, "a"), (0, 0, 10_000, 10_000));
}

#[test]
fn only_a_fit_axis_pans() {
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    size: [100, fit]\n    children:\n      a:\n        type: box\n        at: [-20, 5]\n        anchor: [start, start]\n        size: [10, 10]\n",
    );
    assert_eq!(bx(&g, "c"), (0, 0, 100_000, 10_000));
    assert_eq!(bx(&g, "a"), (-20_000, 0, 10_000, 10_000));
    assert_eq!(origin(&g, "c"), (0, -5_000));
}

#[test]
fn in_flow_children_start_at_the_origin_and_explicit_children_extend_it() {
    // Row of 20 and 30 (extent 50 x 10) plus an explicit 5x5 at (-10, 0): x lo -10, hi 50.
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    layout:\n      mode: stack\n      direction: row\n    children:\n      p:\n        type: box\n        size: [20, 10]\n      q:\n        type: box\n        size: [30, 10]\n      e:\n        type: box\n        at: [-10, 0]\n        anchor: [start, start]\n        size: [5, 5]\n",
    );
    assert_eq!(bx(&g, "c"), (0, 0, 60_000, 10_000));
    assert_eq!(bx(&g, "p").0, 10_000);
    assert_eq!(bx(&g, "q").0, 30_000);
    assert_eq!(bx(&g, "e").0, 0);
}

#[test]
fn min_size_clamps_after_the_bounds_and_content_stays_top_left() {
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    min-size: [100, 100]\n    children:\n      a:\n        type: box\n        at: [10, 10]\n        anchor: [start, start]\n        size: [20, 20]\n",
    );
    assert_eq!(bx(&g, "c"), (0, 0, 100_000, 100_000));
    assert_eq!(bx(&g, "a"), (0, 0, 20_000, 20_000));
}

#[test]
fn an_empty_container_is_zero_by_zero_at_its_origin() {
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [5, 5]\n    anchor: [start, start]\n",
    );
    assert_eq!(bx(&g, "c"), (5_000, 5_000, 0, 0));
    assert_eq!(origin(&g, "c"), (5_000, 5_000));
}

#[test]
fn nested_panning_containers_each_wrap_their_own_content() {
    let g = geo_raw(
        "elements:\n  o:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    children:\n      i:\n        type: container\n        at: [-30, -30]\n        anchor: [start, start]\n        children:\n          m:\n            type: box\n            at: [-10, -10]\n            anchor: [start, start]\n            size: [20, 20]\n",
    );
    assert_eq!(bx(&g, "i"), (0, 0, 20_000, 20_000));
    assert_eq!(bx(&g, "m"), (0, 0, 20_000, 20_000));
    assert_eq!(bx(&g, "o"), (0, 0, 20_000, 20_000));
    assert_eq!(origin(&g, "o"), (30_000, 30_000));
    assert_eq!(origin(&g, "i"), (10_000, 10_000));
}

#[test]
fn only_containers_publish_an_origin() {
    let g = geo_raw(&container(&child("a", "[0, 0]", "[10, 10]")));
    assert!(g.elements["a"].origin.is_none());
    assert!(g.elements["c"].origin.is_some());
}

#[test]
fn a_relative_at_to_a_sibling_resolves_inside_the_panning_container() {
    let two = format!(
        "{}      b:\n        type: box\n        at: [a.right + 10, a.top]\n        anchor: [start, start]\n        size: [20, 10]\n",
        child("a", "[-40, 0]", "[20, 10]")
    );
    let g = geo_raw(&container(&two));
    // a local -40..-20, b local -10..10: lo -40, hi 10 -> width 50, pan 40.
    assert_eq!(bx(&g, "c").2, 50_000);
    assert_eq!(bx(&g, "a"), (0, 0, 20_000, 10_000));
    assert_eq!(bx(&g, "b"), (30_000, 0, 20_000, 10_000));
    // Adding a child far to the left keeps the offset between a and b.
    let three = format!("{two}{}", child("z", "[-100, 0]", "[5, 5]"));
    let g = geo_raw(&container(&three));
    assert_eq!(abs(&g, "b").0 - abs(&g, "a").0, 30_000);
    assert_eq!(bx(&g, "a").0, 60_000);
}

#[test]
fn a_relative_at_to_a_sibling_descendant_resolves_too() {
    let body = "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    children:\n      g:\n        type: container\n        at: [10, 10]\n        anchor: [start, start]\n        children:\n          m:\n            type: box\n            at: [5, 5]\n            anchor: [start, start]\n            size: [10, 10]\n      b:\n        type: box\n        at: [m.right + 1, 0]\n        anchor: [start, start]\n        size: [10, 10]\n";
    let g = geo_raw(body);
    // m sits at the top-left of g (g's own bounds are m), so m's right edge is g.x + 10.
    assert_eq!(abs(&g, "b").0 - abs(&g, "m").0, 11_000);
    assert_eq!(bx(&g, "c").2, 21_000);
}

fn cycle_codes(body: &str) -> Vec<String> {
    let r = resolution_raw(body);
    r.diagnostics.iter().map(|d| d.code.to_string()).collect()
}

#[test]
fn a_relative_at_to_the_container_itself_is_a_cycle() {
    let body = "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    children:\n      a:\n        type: box\n        at: [c.right, 0]\n        anchor: [start, start]\n        size: [10, 10]\n";
    assert!(cycle_codes(body).contains(&"layout.cycle".to_string()));
}

#[test]
fn a_relative_at_to_an_outside_element_on_a_panning_axis_is_a_cycle() {
    let body = "elements:\n  o:\n    type: box\n    at: [500, 0]\n    anchor: [start, start]\n    size: [10, 10]\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    children:\n      a:\n        type: box\n        at: [o.left, 0]\n        anchor: [start, start]\n        size: [10, 10]\n";
    let r = resolution_raw(body);
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "layout.cycle")
        .expect("a cycle");
    assert!(
        d.hint.as_deref().unwrap_or("").contains("fixed size"),
        "{:?}",
        d.hint
    );
}

#[test]
fn a_relative_at_to_an_outside_element_is_fine_on_a_fixed_axis() {
    let body = "elements:\n  o:\n    type: box\n    at: [500, 0]\n    anchor: [start, start]\n    size: [10, 10]\n  c:\n    type: container\n    at: [100, 0]\n    anchor: [start, start]\n    size: [fit, 50]\n    children:\n      a:\n        type: box\n        at: [o.left, 0]\n        anchor: [start, start]\n        size: [10, 10]\n";
    let r = resolution_raw(body);
    // x is fit, so it pans: this is a cycle on x.
    assert!(r.diagnostics.iter().any(|d| d.code == "layout.cycle"));
    let body = body.replace("size: [fit, 50]", "size: [200, 50]");
    let g = geo_raw(&body);
    // o.left = 500; the container origin is x=100, so a is at local 400.
    assert_eq!(bx(&g, "a").0, 400_000);
}

#[test]
fn no_overflow_warning_on_a_panning_axis() {
    let r = resolution_raw(&container(&format!(
        "{}{}",
        child("a", "[-50, -50]", "[10, 10]"),
        child("b", "[20, 20]", "[10, 10]")
    )));
    assert!(
        r.diagnostics.iter().all(|d| d.code != "layout.overflow"),
        "{:#?}",
        r.diagnostics
    );
}

proptest! {
    #[test]
    fn adding_a_child_never_changes_the_offsets_between_the_others(
        xs in proptest::collection::vec((-200i32..200, -200i32..200, 1i32..50, 1i32..50), 2..6),
        extra in (-400i32..400, -400i32..400, 1i32..50, 1i32..50),
    ) {
        let mk = |list: &[(i32, i32, i32, i32)]| {
            let kids: String = list
                .iter()
                .enumerate()
                .map(|(i, (x, y, w, h))| child(&format!("k{i}"), &format!("[{x}, {y}]"), &format!("[{w}, {h}]")))
                .collect();
            geo_raw(&container(&kids))
        };
        let before = mk(&xs);
        let mut more = xs.clone();
        more.push(extra);
        let after = mk(&more);
        for i in 1..xs.len() {
            let (a, b) = (format!("k{}", i - 1), format!("k{i}"));
            prop_assert_eq!(
                abs(&before, &b).0 - abs(&before, &a).0,
                abs(&after, &b).0 - abs(&after, &a).0
            );
            prop_assert_eq!(
                abs(&before, &b).1 - abs(&before, &a).1,
                abs(&after, &b).1 - abs(&after, &a).1
            );
        }
        // The container always wraps its children tightly: nobody sticks out and the box touches all four sides.
        let c = bx(&after, "c");
        let boxes: Vec<_> = (0..more.len()).map(|i| bx(&after, &format!("k{i}"))).collect();
        prop_assert_eq!(boxes.iter().map(|b| b.0).min().unwrap(), 0);
        prop_assert_eq!(boxes.iter().map(|b| b.1).min().unwrap(), 0);
        prop_assert_eq!(boxes.iter().map(|b| b.0 + b.2).max().unwrap(), c.2);
        prop_assert_eq!(boxes.iter().map(|b| b.1 + b.3).max().unwrap(), c.3);
    }
}

#[test]
fn a_container_defaults_to_fit_size_and_a_centered_anchor() {
    // Child 40 x 20 at the local origin: the container fits it (40 x 20) and its center sits at (100, 100).
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [100, 100]\n    children:\n      a:\n        type: box\n        at: [0, 0]\n        anchor: [start, start]\n        size: [40, 20]\n",
    );
    assert_eq!(bx(&g, "c"), (80_000, 90_000, 40_000, 20_000));
    assert_eq!(abs(&g, "a"), (80_000, 90_000, 40_000, 20_000));
}

#[test]
fn a_fixed_size_container_anchors_like_any_element() {
    let g = geo_raw(
        "elements:\n  c:\n    type: container\n    at: [200, 200]\n    anchor: [end, end]\n    size: [100, 60]\n",
    );
    assert_eq!(bx(&g, "c"), (100_000, 140_000, 100_000, 60_000));
}
