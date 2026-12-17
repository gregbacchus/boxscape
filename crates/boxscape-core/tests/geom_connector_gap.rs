//! Connector labels get room in auto-layout: the gap between two consecutive siblings grows to fit the
//! label of a connector joining their facing sides (feature 005, FR-043, contracts/connector-gap.md).
//! Mono 10 text: a glyph is 6 wide, a line is 12.5 high; `marker.size` is 8, the clearance on each side.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

fn doc(dir: &str, gap: i64, from: &str, to: &str, label: &str) -> String {
    format!(
        "elements:\n  c:\n    type: container\n    at: [0, 0]\n    anchor: [start, start]\n    layout:\n      mode: stack\n      direction: {dir}\n      gap: {gap}\n    children:\n      a:\n        type: box\n        size: [40, 20]\n      b:\n        type: box\n        size: [40, 20]\n      d:\n        type: box\n        size: [40, 20]\nconnectors:\n  k:\n    from: {from}\n    to: {to}\n    labels:\n      - text: {label}\n"
    )
}

#[test]
fn a_row_gap_grows_to_the_label_width_plus_clearance() {
    // 10 glyphs = 60, plus 8 each side = 76 > gap 10: b starts at 40 + 76 = 116; d keeps the plain gap.
    let g = geo_raw(&doc("row", 10, "a.right", "b.left", "abcdefghij"));
    assert_eq!(bx(&g, "b").0, 116_000);
    assert_eq!(bx(&g, "d").0, 116_000 + 40_000 + 10_000);
}

#[test]
fn a_gap_that_is_already_large_enough_is_unchanged() {
    let g = geo_raw(&doc("row", 100, "a.right", "b.left", "ab"));
    assert_eq!(bx(&g, "b").0, 140_000);
}

#[test]
fn a_column_gap_grows_to_the_label_height_plus_clearance() {
    // One line is 12.5 high, plus 16 = 28.5: b starts at 20 + 28.5.
    let g = geo_raw(&doc("column", 10, "a.bottom", "b.top", "ab"));
    assert_eq!(bx(&g, "b").1, 48_500);
}

#[test]
fn a_connector_in_either_direction_and_a_bare_id_count() {
    let g = geo_raw(&doc("row", 10, "b.left", "a.right", "abcdefghij"));
    assert_eq!(bx(&g, "b").0, 116_000);
    let g = geo_raw(&doc("row", 10, "a", "b", "abcdefghij"));
    assert_eq!(bx(&g, "b").0, 116_000);
}

#[test]
fn connectors_that_do_not_face_each_other_along_the_flow_add_nothing() {
    let g = geo_raw(&doc("row", 10, "a.top", "b.top", "abcdefghij"));
    assert_eq!(bx(&g, "b").0, 50_000);
    // Non-adjacent siblings: a to d is not a pair.
    let g = geo_raw(&doc("row", 10, "a.right", "d.left", "abcdefghij"));
    assert_eq!(bx(&g, "b").0, 50_000);
}

#[test]
fn a_connector_without_a_label_adds_nothing() {
    let body =
        doc("row", 10, "a.right", "b.left", "x").replace("    labels:\n      - text: x\n", "");
    assert_eq!(bx(&geo_raw(&body), "b").0, 50_000);
}
