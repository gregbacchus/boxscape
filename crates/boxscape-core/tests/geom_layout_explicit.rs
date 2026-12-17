//! Explicit children, overflow, clip and slots (contracts/layout.md L6, L7).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

#[test]
fn explicit_children_are_removed_from_flow() {
    let g = geo("elements:
  c:
    type: container
    size: [200, 100]
    layout:
      mode: stack
    children:
      a:
        type: box
        size: [30, 20]
      x:
        type: box
        at: [5, 7]
        size: [10, 10]
      b:
        type: box
        size: [40, 20]
");
    assert_eq!(bx(&g, "x"), (5_000, 7_000, 10_000, 10_000));
    assert_eq!(bx(&g, "b").0, 30_000); // b follows a directly
}

#[test]
fn a_fit_container_grows_to_include_explicit_children() {
    // flow child 30 x 20; explicit child ends at x = 50 + 10 = 60 -> width 60, height 20
    let g = geo("elements:
  c:
    type: container
    layout:
      mode: stack
    children:
      a:
        type: box
        size: [30, 20]
      x:
        type: box
        at: [50, 0]
        size: [10, 10]
");
    assert_eq!(bx(&g, "c"), (0, 0, 60_000, 20_000));
}

#[test]
fn value_forms_percent_and_relative() {
    let g = geo("elements:
  c:
    type: container
    size: [200, 100]
    children:
      a:
        type: box
        at: [10, 10]
        size: [30, 20]
      p:
        type: box
        at: [\"50%\", \"10%\"]
        size: [10, 10]
      r:
        type: box
        at: [\"a.right + 10\", \"a.top\"]
        size: [10, 10]
");
    assert_eq!(bx(&g, "p"), (100_000, 10_000, 10_000, 10_000));
    assert_eq!(bx(&g, "r"), (50_000, 10_000, 10_000, 10_000)); // 10 + 30 + 10, 10
}

#[test]
fn a_relative_value_may_cross_containers() {
    // a is at (100, 50) in the root; b is inside c (at (20, 20) in the root, no padding)
    // b.x = a.right (130) - c content origin (20) = 110
    let g = geo("elements:
  a:
    type: box
    at: [100, 50]
    size: [30, 10]
  c:
    type: container
    at: [20, 20]
    size: [300, 100]
    children:
      b:
        type: box
        at: [\"a.right\", 0]
        size: [10, 10]
");
    assert_eq!(bx(&g, "b").0, 110_000);
    assert_eq!(abs(&g, "b").0, 130_000);
}

#[test]
fn fill_under_none_is_the_parent_content_size() {
    let g = geo("elements:
  c:
    type: container
    padding: 10
    size: [100, 60]
    children:
      a:
        type: box
        size: [fill, fill]
");
    assert_eq!(bx(&g, "a"), (0, 0, 80_000, 40_000));
}

const OVERFLOWING: &str = "elements:
  c:
    type: container
    size: [50, 50]
    CLIP
    children:
      a:
        type: box
        at: [40, 0]
        size: [30, 10]
";

#[test]
fn a_fixed_container_keeps_its_size_and_warns_about_children_outside_it() {
    let r = resolution(&OVERFLOWING.replace("    CLIP\n", ""));
    let g = r.geometry.unwrap();
    assert_eq!(bx(&g, "c").2, 50_000);
    let w: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "layout.overflow")
        .collect();
    assert_eq!(w.len(), 1, "{:?}", r.diagnostics);
    assert!(w[0].message.contains('a'), "{:?}", w[0]);
}

#[test]
fn clip_suppresses_the_overflow_warning_and_is_published() {
    let r = resolution(&OVERFLOWING.replace("CLIP", "clip: true"));
    assert!(
        r.diagnostics.iter().all(|d| d.code != "layout.overflow"),
        "{:?}",
        r.diagnostics
    );
    assert!(r.geometry.unwrap().elements["c"].clipped);
}

fn slot_doc(kind: &str, slots: &str, size: &str) -> String {
    format!(
        "elements:\n  c:\n    type: container\n    kind: {kind}\n    size: {size}\n    slots:\n{slots}    children:\n      b:\n        type: box\n        size: [fill, fill]\n"
    )
}

#[test]
fn a_card_reserves_header_and_footer_bands_from_the_theme() {
    // header: top, text 12.5 high + 2 x 4 = 20.5; footer: bottom, 12.5 + 2 x 2 = 16.5
    let g = geo(&slot_doc(
        "card",
        "      header: H\n      footer: F\n",
        "[100, 100]",
    ));
    let c = &g.elements["c"];
    assert_eq!(tup(&c.slots["header"].r#box), (0, 0, 100_000, 20_500));
    assert_eq!(tup(&c.slots["footer"].r#box), (0, 83_500, 100_000, 16_500));
    assert_eq!(tup(&c.content), (0, 20_500, 100_000, 63_000));
    // the body child fills the content box
    assert_eq!(bx(&g, "b"), (0, 0, 100_000, 63_000));
    assert_eq!(abs(&g, "b"), (0, 20_500, 100_000, 63_000));
    // header text: 1 glyph = 6 wide, centered: x = (100 - 6) / 2 = 47; y = band top + 4
    let t = c.slots["header"].text.as_ref().unwrap();
    assert_eq!(
        (t.at.x.thousandths(), t.at.y.thousandths()),
        (47_000, 4_000)
    );
}

#[test]
fn several_slots_on_one_edge_stack_inward_in_slot_order() {
    let g = geo(&slot_doc(
        "panel",
        "      title: T\n      subtitle: S\n",
        "[100, 100]",
    ));
    let c = &g.elements["c"];
    assert_eq!(tup(&c.slots["title"].r#box), (0, 0, 100_000, 20_500));
    assert_eq!(
        tup(&c.slots["subtitle"].r#box),
        (0, 20_500, 100_000, 16_500)
    );
    assert_eq!(tup(&c.content), (0, 37_000, 100_000, 63_000));
}

#[test]
fn a_left_slot_with_a_theme_size_reserves_that_width_even_when_empty() {
    let g = geo(&slot_doc("lane", "", "[200, 100]"));
    let c = &g.elements["c"];
    assert_eq!(tup(&c.slots["header"].r#box), (0, 0, 40_000, 100_000));
    assert_eq!(tup(&c.content), (40_000, 0, 160_000, 100_000));
}

#[test]
fn an_empty_slot_without_a_size_reserves_nothing() {
    let g = geo(&slot_doc("card", "      header: H\n", "[100, 100]"));
    let c = &g.elements["c"];
    assert!(!c.slots.contains_key("footer"));
    assert_eq!(tup(&c.content), (0, 20_500, 100_000, 79_500));
}

#[test]
fn a_fit_container_adds_the_slot_bands_to_its_size() {
    // body child 60 x 30 plus header 20.5 and footer 16.5 -> 100 wide needs max(60, header 6+8, ...) = 60; 67 high
    let g = geo("elements:
  c:
    type: container
    kind: card
    slots:
      header: H
      footer: F
    children:
      b:
        type: box
        size: [60, 30]
");
    assert_eq!(bx(&g, "c"), (0, 0, 60_000, 67_000));
}
