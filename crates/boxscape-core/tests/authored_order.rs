//! Authored order is meaningful: elements and children keep the order they were written in, the canonical
//! form preserves it, and auto-layout uses it (feature 005, FR-044).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::canon::canonicalize;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use geom_common::*;

const DOC: &str = "boxscape: \"0.1\"\ntitle: T\nelements:\n  web:\n    type: box\n  api:\n    type: box\n  db:\n    type: box\n";

fn canon(s: &str) -> String {
    canonicalize(&load(
        s.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    ))
    .unwrap()
}

#[test]
fn the_canonical_form_keeps_the_authored_order_of_elements() {
    let out = canon(DOC);
    let at = |id: &str| out.find(&format!("  {id}:")).unwrap();
    assert!(at("web") < at("api") && at("api") < at("db"), "{out}");
    assert_eq!(canon(&out), out, "canonical text is a fixed point");
}

#[test]
fn auto_layout_follows_the_authored_order_not_the_id_order() {
    let g = geo_raw(
        "elements:\n  web:\n    type: box\n    size: [30, 10]\n  api:\n    type: box\n    size: [30, 10]\n  db:\n    type: box\n    size: [30, 10]\n  grp:\n    type: container\n    children:\n      z:\n        type: box\n        size: [20, 10]\n      a:\n        type: box\n        size: [20, 10]\n",
    );
    let xs: Vec<i64> = ["web", "api", "db"].iter().map(|i| bx(&g, i).0).collect();
    assert!(xs[0] < xs[1] && xs[1] < xs[2], "{xs:?}");
    assert!(bx(&g, "z").0 < bx(&g, "a").0);
}

#[test]
fn an_explicit_order_still_wins_over_authored_order() {
    let g = geo_raw(
        "elements:\n  a:\n    type: box\n    order: 2\n    size: [30, 10]\n  b:\n    type: box\n    order: 1\n    size: [30, 10]\n",
    );
    assert!(bx(&g, "b").0 < bx(&g, "a").0);
}

#[test]
fn inserting_an_element_in_the_middle_changes_only_that_region() {
    let with = DOC.replace("  api:\n", "  cache:\n    type: box\n  api:\n");
    let (a, b) = (canon(DOC), canon(&with));
    assert_eq!(b.lines().count(), a.lines().count() + 2);
    assert!(b.contains("  cache:\n    type: box\n  api:"));
}

#[test]
fn the_root_flows_with_the_themes_container_gap() {
    // FR-045: the root lays out like an unstyled container, so a `container` gap rule spaces its children.
    let g = geo_raw(
        "styles:\n  - select: container\n    set:\n      gap: 12\nelements:\n  a:\n    type: box\n    size: [30, 10]\n  b:\n    type: box\n    size: [30, 10]\n",
    );
    assert_eq!(bx(&g, "b").0, 42_000);
}
