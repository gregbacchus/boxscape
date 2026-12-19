//! The canvas rectangle (contracts/layout.md L9; spec G-027).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::{Limits, diag::code, geom::resolve, load, resolver::InMemoryResolver};
use geom_common::*;

#[test]
fn an_empty_diagram_has_twice_the_margin_on_each_side() {
    let g = geo("");
    assert_eq!(tup(&g.canvas), (0, 0, 32_000, 32_000));
}

#[test]
fn auto_is_the_content_bounds_grown_by_the_default_margin() {
    // element (10, 20, 100, 50) grown by 16 -> (-6, 4, 132, 82)
    let g = geo("elements:\n  a:\n    type: box\n    at: [10, 20]\n    size: [100, 50]\n");
    assert_eq!(tup(&g.canvas), (-6_000, 4_000, 132_000, 82_000));
}

#[test]
fn the_space_canvas_token_overrides_the_margin() {
    let g = geo(
        "tokens:\n  space.canvas: 4\nelements:\n  a:\n    type: box\n    at: [10, 20]\n    size: [100, 50]\n",
    );
    assert_eq!(tup(&g.canvas), (6_000, 16_000, 108_000, 58_000));
}

#[test]
fn a_fixed_canvas_does_not_move_content() {
    let g = geo(
        "canvas:\n  size: [300, 200]\nelements:\n  a:\n    type: box\n    at: [10, 20]\n    size: [100, 50]\n",
    );
    assert_eq!(tup(&g.canvas), (0, 0, 300_000, 200_000));
    assert_eq!(abs(&g, "a"), (10_000, 20_000, 100_000, 50_000));
}

#[test]
fn a_curve_can_push_the_auto_canvas_outside_the_n1_range() {
    let doc = include_str!("../../../examples/errors/canvas-overflow.yaml");
    let limits = Limits::default();
    let resolver = InMemoryResolver::new();
    let loaded = load(doc.as_bytes(), &limits, &resolver);
    assert!(loaded.is_valid(), "{:?}", loaded.diagnostics);
    let outcome = resolve(&loaded, &limits);
    assert!(
        outcome.geometry.is_none(),
        "an out-of-range canvas resolved"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|d| { d.code == code::RESOLVE_OVERFLOW && d.path() == "canvas" })
    );

    let nearer = doc.replace("680000", "660000");
    let loaded = load(nearer.as_bytes(), &limits, &resolver);
    assert!(resolve(&loaded, &limits).is_ok());
}

#[test]
fn canvas_range_includes_the_boundary_and_rejects_larger_values() {
    let largest = geo("tokens:\n  space.canvas: 500000\n");
    assert_eq!(tup(&largest.canvas), (0, 0, 1_000_000_000, 1_000_000_000));

    for input in [
        "tokens:\n  space.canvas: 500000.001\n",
        "canvas:\n  size: [1000000.001, 20]\n",
        "elements:\n  a:\n    type: box\n    at: [999990, 0]\n    size: [1, 1]\n",
        "elements:\n  a:\n    type: box\n    at: [-999990, 0]\n    size: [1, 1]\n",
    ] {
        let diagnostics = errors(input);
        assert!(diagnostics.iter().any(|d| d.code == code::RESOLVE_OVERFLOW));
    }
}

#[test]
fn nested_elements_count_through_their_absolute_boxes() {
    let g = geo("elements:
  c:
    type: container
    at: [100, 100]
    size: [50, 50]
    children:
      a:
        type: box
        at: [60, 0]
        size: [20, 20]
");
    // union of c (100..150) and a (160..180) in x; y 100..150: grown by 16
    assert_eq!(tup(&g.canvas), (84_000, 84_000, 112_000, 82_000));
}
