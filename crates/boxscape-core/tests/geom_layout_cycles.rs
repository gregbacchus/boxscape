//! Cycles, overflow and all-or-nothing errors (contracts/layout.md L1; spec G-025, G-003).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

#[test]
fn a_percent_of_a_fit_parent_is_a_cycle() {
    let d = errors(
        "elements:
  c:
    type: container
    children:
      a:
        type: box
        size: [\"50%\", 10]
",
    );
    let cyc: Vec<_> = d.iter().filter(|d| d.code == "layout.cycle").collect();
    assert_eq!(cyc.len(), 1, "{d:?}");
    assert!(
        cyc[0].message.contains('a') && cyc[0].message.contains('c'),
        "{:?}",
        cyc[0]
    );
    assert!(cyc[0].hint.is_some());
}

/// A child positioned from its fit parent's right edge: the parent's size depends on the child.
const SELF_REFERENCE: &str = "  b:
    type: container
    children:
      a:
        type: box
        at: [\"b.right\", 0]
        size: [10, 10]
";

#[test]
fn a_child_placed_from_its_fit_parent_is_a_cycle_naming_both_elements() {
    let d = errors(&format!("elements:\n{SELF_REFERENCE}"));
    let c = d.iter().find(|d| d.code == "layout.cycle").expect("cycle");
    assert!(
        c.message.contains("'a'") && c.message.contains("'b'"),
        "{c:?}"
    );
}

#[test]
fn every_cycle_is_reported_in_one_pass() {
    let d = errors(&format!(
        "elements:
{SELF_REFERENCE}  c:
    type: container
    at: [0, 50]
    children:
      x:
        type: box
        size: [\"50%\", 10]
"
    ));
    assert_eq!(
        d.iter().filter(|d| d.code == "layout.cycle").count(),
        2,
        "{d:?}"
    );
}

#[test]
fn percent_at_the_root_of_an_auto_canvas_is_a_cycle() {
    let d = errors("elements:\n  a:\n    type: box\n    size: [\"50%\", 10]\n");
    assert!(d.iter().any(|d| d.code == "layout.cycle"), "{d:?}");
}

#[test]
fn percent_at_the_root_of_a_fixed_canvas_resolves_against_it() {
    let g = geo(
        "canvas:\n  size: [200, 100]\nelements:\n  a:\n    type: box\n    size: [\"50%\", \"50%\"]\n",
    );
    assert_eq!(bx(&g, "a"), (0, 0, 100_000, 50_000));
}

#[test]
fn coordinates_beyond_the_range_are_resolve_overflow() {
    // 9,000,000 du is 9e9 thousandths, above the 1e9 limit
    let d = errors("elements:\n  a:\n    type: box\n    at: [9000000, 0]\n    size: [10, 10]\n");
    let o = d
        .iter()
        .find(|d| d.code == "resolve.overflow")
        .expect("overflow");
    assert!(o.message.contains("'a'"), "{o:?}");
}
