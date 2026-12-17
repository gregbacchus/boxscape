//! Boxes on a tinted container take the surface color (feature 005, FR-049; contracts/default-size.md D7).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::model::Id;
use boxscape_core::model::theme::Scalar;
use boxscape_core::resolver::InMemoryResolver;

/// The `fill` of element `id` under the default theme.
fn fill(body: &str, id: &str) -> String {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\nelements:\n{body}");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:#?}\n{doc}", l.diagnostics);
    let s = boxscape_core::theme::effective_style(&l, &Id::parse(id).unwrap());
    match s.0.get("fill") {
        Some(Scalar::Text(t)) => t.clone(),
        o => panic!("fill: {o:?}"),
    }
}

const BLUE: &str = "#dbeafe";
const SURFACE: &str = "#ffffff"; // color.canvas of the default palette
const ROSE: &str = "#ffe4e6";

fn group(class: &str, child: &str) -> String {
    format!(
        "  g:\n    type: container\n    class:\n      - {class}\n    children:\n      a:\n        type: box\n{child}"
    )
}

#[test]
fn an_unclassed_box_on_a_blue_container_is_a_surface_card() {
    assert_eq!(fill(&group("blue", ""), "a"), SURFACE);
}

#[test]
fn every_color_class_gives_its_boxes_the_surface() {
    for h in ["gray", "blue", "indigo", "violet", "green", "amber", "rose"] {
        assert_eq!(fill(&group(h, ""), "a"), SURFACE, "{h}");
    }
}

#[test]
fn a_box_that_names_a_color_class_keeps_it() {
    let child = "        class:\n          - rose\n";
    assert_eq!(fill(&group("blue", child), "a"), ROSE);
    // even the container's own color, when asked for
    let child = "        class:\n          - blue\n";
    assert_eq!(fill(&group("blue", child), "a"), BLUE);
}

#[test]
fn boxes_in_an_unclassed_container_stay_blue() {
    let body = "  g:\n    type: container\n    children:\n      a:\n        type: box\n";
    assert_eq!(fill(body, "a"), BLUE);
}

#[test]
fn a_box_outside_any_container_stays_blue() {
    assert_eq!(fill("  a:\n    type: box\n", "a"), BLUE);
}

#[test]
fn the_surface_applies_at_any_depth_below_the_tint() {
    let body = "  g:\n    type: container\n    class:\n      - amber\n    children:\n      inner:\n        type: container\n        children:\n          a:\n            type: box\n";
    assert_eq!(fill(body, "a"), SURFACE);
}

/// The `padding` of element `id` under the default theme, as written.
fn padding(shape: &str, id: &str) -> String {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    shape: {shape}\n"
    );
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:#?}\n{doc}", l.diagnostics);
    let s = boxscape_core::theme::effective_style(&l, &Id::parse(id).unwrap());
    match s.0.get("padding") {
        Some(Scalar::Number(n)) => n.to_string(),
        Some(Scalar::Text(t)) => t.clone(),
        o => panic!("padding: {o:?}"),
    }
}

#[test]
fn cylinders_pad_less_than_other_boxes() {
    // space.3 is 16, space.2 is 8: a cylinder's caps already use up room.
    assert_eq!(padding("rectangle", "a"), "16");
    assert_eq!(padding("cylinder", "a"), "8");
    assert_eq!(padding("cylinder-horizontal", "a"), "8");
}
