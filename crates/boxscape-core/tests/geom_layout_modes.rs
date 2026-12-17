//! Layout modes: stack, flow, grid, none, justify, align, margins, order (contracts/layout.md L4, L5).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

fn boxes(sizes: &[(&str, i64, i64)]) -> String {
    let mut s = String::new();
    for (id, w, h) in sizes {
        s.push_str(&format!(
            "      {id}:\n        type: box\n        size: [{w}, {h}]\n"
        ));
    }
    s
}

fn container(layout: &str, w: i64, h: i64, children: &str) -> String {
    format!(
        "elements:\n  c:\n    type: container\n    padding: 10\n    size: [{w}, {h}]\n    layout:\n{layout}    children:\n{children}"
    )
}

#[test]
fn a_stack_row_places_children_along_x_with_a_gap() {
    let g = geo(&container(
        "      mode: stack\n      gap: 5\n",
        220,
        120,
        &boxes(&[("a", 30, 20), ("b", 40, 10)]),
    ));
    assert_eq!(bx(&g, "a"), (0, 0, 30_000, 20_000));
    assert_eq!(bx(&g, "b"), (35_000, 0, 40_000, 10_000));
    assert_eq!(abs(&g, "b"), (45_000, 10_000, 40_000, 10_000));
}

#[test]
fn a_stack_column_changes_positions_only() {
    let g = geo(&container(
        "      mode: stack\n      direction: column\n      gap: 5\n",
        220,
        120,
        &boxes(&[("a", 30, 20), ("b", 40, 10)]),
    ));
    assert_eq!(bx(&g, "a"), (0, 0, 30_000, 20_000));
    assert_eq!(bx(&g, "b"), (0, 25_000, 40_000, 10_000));
}

#[test]
fn align_places_children_on_the_cross_axis() {
    // content height 100 (120 - 2x10); heights 20 and 10
    let kids = boxes(&[("a", 30, 20), ("b", 40, 10)]);
    let g = geo(&container(
        "      mode: stack\n      align: center\n",
        220,
        120,
        &kids,
    ));
    assert_eq!((bx(&g, "a").1, bx(&g, "b").1), (40_000, 45_000)); // (100-20)/2, (100-10)/2
    let g = geo(&container(
        "      mode: stack\n      align: end\n",
        220,
        120,
        &kids,
    ));
    assert_eq!((bx(&g, "a").1, bx(&g, "b").1), (80_000, 90_000));
}

#[test]
fn stretch_resizes_only_children_with_an_unset_or_fill_cross_size() {
    let g = geo("elements:
  c:
    type: container
    padding: 10
    size: [220, 120]
    layout:
      mode: stack
      align: stretch
    children:
      a:
        type: box
        size: [30, 20]
      b:
        type: box
      d:
        type: box
        size: [30, fill]
");
    assert_eq!(bx(&g, "a").3, 20_000); // fixed stays
    assert_eq!(bx(&g, "b").3, 100_000); // unset stretches
    assert_eq!(bx(&g, "d").3, 100_000); // fill stretches
}

#[test]
fn justify_center_rounds_half_away_from_zero() {
    // content 200 wide; 30 + 5 + 40 = 75 used; free 125 -> offset 62.5
    let kids = boxes(&[("a", 30, 20), ("b", 40, 10)]);
    let doc = container(
        "      mode: stack\n      gap: 5\n      justify: center\n",
        220,
        120,
        &kids,
    );
    let g = geo(&doc);
    assert_eq!((bx(&g, "a").0, bx(&g, "b").0), (62_500, 97_500));
    // content 200.001: free 125.001 -> 62.5005 -> 62.501 (half away from zero)
    let g = geo(&doc.replace("size: [220, 120]", "size: [220.001, 120]"));
    assert_eq!(bx(&g, "a").0, 62_501);
}

#[test]
fn justify_end_pushes_to_the_far_edge() {
    let g = geo(&container(
        "      mode: stack\n      justify: end\n",
        220,
        120,
        &boxes(&[("a", 30, 20), ("b", 40, 10)]),
    ));
    assert_eq!(bx(&g, "a").0, 130_000); // 200 - 70
    assert_eq!(bx(&g, "b").0, 160_000);
}

#[test]
fn space_between_gives_the_leftover_thousandths_to_the_first_gaps() {
    let kids = boxes(&[("a", 10, 10), ("b", 10, 10), ("d", 10, 10)]);
    // content 100: free 70 over 2 gaps = 35 each -> 0, 45, 90
    let g = geo(&container(
        "      mode: stack\n      justify: space-between\n",
        120,
        40,
        &kids,
    ));
    assert_eq!(
        (bx(&g, "a").0, bx(&g, "b").0, bx(&g, "d").0),
        (0, 45_000, 90_000)
    );
    // content 100.001: free 70.001 over 2 gaps -> 35 each, the leftover 0.001 goes to the first gap
    let doc = container(
        "      mode: stack\n      justify: space-between\n",
        120,
        40,
        &kids,
    )
    .replace("size: [120, 40]", "size: [120.001, 40]");
    let g = geo(&doc);
    assert_eq!((bx(&g, "b").0, bx(&g, "d").0), (45_001, 90_001));
}

#[test]
fn space_between_with_one_child_behaves_as_start() {
    let g = geo(&container(
        "      mode: stack\n      justify: space-between\n",
        120,
        40,
        &boxes(&[("a", 10, 10)]),
    ));
    assert_eq!(bx(&g, "a").0, 0);
}

#[test]
fn margins_add_around_flow_children() {
    // a has margin 5: placed at 5, occupies 5 + 30 + 5; b follows at 40 + gap 2 = 42
    let g = geo("elements:
  c:
    type: container
    size: [200, 100]
    layout:
      mode: stack
      gap: 2
    children:
      a:
        type: box
        margin: 5
        size: [30, 20]
      b:
        type: box
        size: [10, 10]
");
    assert_eq!(bx(&g, "a"), (5_000, 5_000, 30_000, 20_000));
    assert_eq!(bx(&g, "b").0, 42_000);
}

#[test]
fn children_are_ordered_by_order_then_id() {
    let g = geo("elements:
  c:
    type: container
    size: [200, 100]
    layout:
      mode: stack
    children:
      a:
        type: box
        order: 1
        size: [10, 10]
      b:
        type: box
        size: [10, 10]
      d:
        type: box
        size: [10, 10]
");
    assert_eq!(
        (bx(&g, "b").0, bx(&g, "d").0, bx(&g, "a").0),
        (0, 10_000, 20_000)
    );
}

#[test]
fn flow_wraps_only_when_strictly_greater() {
    // content 100, gap 10, widths 40: a at 0, b at 50 (40+10+40 = 90 <= 100), c wraps
    let kids = boxes(&[("a", 40, 20), ("b", 40, 20), ("d", 40, 20)]);
    let g = geo(&container(
        "      mode: flow\n      gap: 10\n",
        120,
        100,
        &kids,
    ));
    assert_eq!(bx(&g, "b"), (50_000, 0, 40_000, 20_000));
    assert_eq!(bx(&g, "d"), (0, 30_000, 40_000, 20_000)); // next line: 20 + gap 10
    // 45 + 10 + 45 = 100 is not greater than 100: stays on the line
    let kids = boxes(&[("a", 45, 20), ("b", 45, 20)]);
    let g = geo(&container(
        "      mode: flow\n      gap: 10\n",
        120,
        100,
        &kids,
    ));
    assert_eq!(bx(&g, "b").0, 55_000);
    assert_eq!(bx(&g, "b").1, 0);
}

#[test]
fn a_stack_with_wrap_true_behaves_exactly_as_flow() {
    let kids = boxes(&[("a", 40, 20), ("b", 40, 20), ("d", 40, 20)]);
    let flow = geo(&container(
        "      mode: flow\n      gap: 10\n",
        120,
        100,
        &kids,
    ));
    let stack = geo(&container(
        "      mode: stack\n      gap: 10\n      wrap: true\n",
        120,
        100,
        &kids,
    ));
    for id in ["a", "b", "d"] {
        assert_eq!(bx(&flow, id), bx(&stack, id));
    }
}

#[test]
fn a_grid_sizes_columns_and_rows_to_their_widest_and_tallest_cells() {
    // 2 columns: col widths max(30,20)=30, max(50,10)=50; row heights max(20,10)=20, max(40,10)=40
    let kids = boxes(&[("a", 30, 20), ("b", 50, 10), ("d", 20, 40), ("e", 10, 10)]);
    let g = geo(&container(
        "      mode: grid\n      columns: 2\n      gap: 5\n",
        200,
        200,
        &kids,
    ));
    assert_eq!(bx(&g, "a"), (0, 0, 30_000, 20_000));
    assert_eq!(bx(&g, "b"), (35_000, 0, 50_000, 10_000));
    assert_eq!(bx(&g, "d"), (0, 25_000, 20_000, 40_000));
    assert_eq!(bx(&g, "e"), (35_000, 25_000, 10_000, 10_000));
}

#[test]
fn mode_none_places_by_at_and_defaults_to_the_origin() {
    let g = geo("elements:
  c:
    type: container
    padding: 10
    size: [100, 100]
    layout:
      mode: none
    children:
      a:
        type: box
        size: [10, 10]
      b:
        type: box
        at: [40, 30]
        size: [10, 10]
");
    assert_eq!(bx(&g, "a"), (0, 0, 10_000, 10_000));
    assert_eq!(bx(&g, "b"), (40_000, 30_000, 10_000, 10_000));
    assert_eq!(abs(&g, "b"), (50_000, 40_000, 10_000, 10_000));
}

#[test]
fn a_fit_container_sizes_a_stack_row_from_its_children() {
    // widths 30 + 40 + gap 5 = 75; heights max(20, 10) = 20; padding 10 -> 95 x 40
    let g = geo("elements:
  c:
    type: container
    padding: 10
    layout:
      mode: stack
      gap: 5
    children:
      a:
        type: box
        size: [30, 20]
      b:
        type: box
        size: [40, 10]
");
    assert_eq!(bx(&g, "c"), (0, 0, 95_000, 40_000));
}
