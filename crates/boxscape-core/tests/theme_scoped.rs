//! L3 container-scoped stylesheets, inheritance, and theme slot layouts (FR-015, FR-019).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::{Id, Scalar};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_style;
use boxscape_core::{Loaded, load};

fn run(doc: &str, r: &InMemoryResolver) -> Loaded {
    load(doc.as_bytes(), &Limits::default(), r)
}

fn prop(l: &Loaded, id: &str, name: &str) -> Option<Scalar> {
    effective_style(l, &Id::parse(id).unwrap())
        .0
        .get(name)
        .cloned()
}

fn text(s: &str) -> Option<Scalar> {
    Some(Scalar::Text(s.into()))
}

const NESTED: &str = "boxscape: \"0.1\"
title: T
styles:
  - select: box
    set:
      fill: \"#111111\"
elements:
  outer:
    type: container
    styles:
      - select: box
        set:
          fill: \"#222222\"
          stroke: \"#aaaaaa\"
    children:
      inner:
        type: container
        styles:
          - select: box
            set:
              fill: \"#333333\"
        children:
          deep:
            type: box
      sibling:
        type: box
  outside:
    type: box
";

#[test]
fn scoped_rules_apply_only_inside_and_nearer_ancestor_wins() {
    let l = run(NESTED, &InMemoryResolver::new());
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
    assert_eq!(
        prop(&l, "deep", "fill"),
        text("#333333"),
        "nearest container wins"
    );
    assert_eq!(
        prop(&l, "deep", "stroke"),
        text("#aaaaaa"),
        "outer rule still supplies other properties"
    );
    assert_eq!(prop(&l, "sibling", "fill"), text("#222222"));
    assert_eq!(
        prop(&l, "outside", "fill"),
        text("#111111"),
        "L2 only outside the scope"
    );
}

#[test]
fn scoped_rules_beat_the_diagram_stylesheet_whatever_the_specificity() {
    let doc = NESTED.replace(
        "  - select: box\n    set:\n      fill: \"#111111\"",
        "  - select: box.x\n    set:\n      fill: \"#111111\"",
    );
    let l = run(
        &doc.replace(
            "      sibling:\n        type: box",
            "      sibling:\n        type: box\n        class:\n          - x",
        ),
        &InMemoryResolver::new(),
    );
    assert_eq!(prop(&l, "sibling", "fill"), text("#222222"));
}

#[test]
fn a_scoped_selector_that_cannot_match_inside_warns() {
    let doc = "boxscape: \"0.1\"
title: T
elements:
  c:
    type: container
    styles:
      - select: connector
        set:
          stroke: \"#000000\"
    children:
      a:
        type: box
";
    let l = run(doc, &InMemoryResolver::new());
    let w: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "ref.unknown_class" || d.message.contains("scope"))
        .collect();
    assert!(!w.is_empty(), "{:#?}", l.diagnostics);
    assert!(l.is_valid());
}

#[test]
fn inheritable_properties_flow_down_and_others_do_not() {
    let doc = "boxscape: \"0.1\"
title: T
styles:
  - select: container
    set:
      text.align: end
      fill: \"#00ff00\"
      line.height: 2
  - select: box.small
    set:
      line.height: 3
elements:
  c:
    type: container
    children:
      a:
        type: box
      b:
        type: box
        class:
          - small
";
    let l = run(doc, &InMemoryResolver::new());
    assert_eq!(prop(&l, "a", "text.align"), text("end"));
    assert_eq!(
        prop(&l, "a", "fill"),
        text("#f1f5f9"),
        "the container fill is not inherited; the box takes the default theme's fill"
    );
    assert_eq!(
        prop(&l, "b", "line.height"),
        Some(Scalar::Number(boxscape_core::value::Num::from_thousandths(
            3_000
        )))
    );
    assert_eq!(
        prop(&l, "a", "line.height"),
        Some(Scalar::Number(boxscape_core::value::Num::from_thousandths(
            2_000
        )))
    );
}

#[test]
fn descendant_selectors_see_real_ancestors() {
    let doc = "boxscape: \"0.1\"
title: T
styles:
  - select: container.card > box
    set:
      fill: \"#010101\"
  - select: container.card box
    set:
      stroke: \"#020202\"
elements:
  c:
    type: container
    kind: card
    class:
      - card
    children:
      a:
        type: box
      g:
        type: container
        children:
          deep:
            type: box
";
    let l = run(doc, &InMemoryResolver::new());
    assert_eq!(prop(&l, "a", "fill"), text("#010101"));
    assert_eq!(prop(&l, "deep", "fill"), text("#f1f5f9"));
    assert_eq!(prop(&l, "deep", "stroke"), text("#020202"));
}

#[test]
fn theme_slot_layouts_cannot_add_or_remove_slots() {
    let r = InMemoryResolver::new().with_theme(
        "./t.theme.yaml",
        "theme: t\ncontainers:\n  card:\n    header:\n      placement: top\n    sidebar:\n      placement: left\n  tab:\n    header:\n      placement: top\n  panel:\n    title:\n      placement: sideways\n",
    );
    let doc = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t.theme.yaml\n";
    let l = run(doc, &r);
    let c: Vec<_> = l.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(
        c.iter().filter(|c| **c == "theme.unknown_slot").count(),
        1,
        "{c:?}"
    );
    assert!(c.contains(&"schema.bad_enum"), "unknown kind 'tab': {c:?}");
    assert!(c.contains(&"schema.wrong_type"), "bad placement: {c:?}");
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "theme.unknown_slot")
        .unwrap();
    assert!(
        d.location
            .as_ref()
            .unwrap()
            .path
            .starts_with("theme[./t.theme.yaml].containers.card")
    );
    assert!(d.hint.as_ref().unwrap().contains("header, footer"));
}
