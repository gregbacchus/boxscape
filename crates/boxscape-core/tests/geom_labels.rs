//! Connector label boxes (contracts/routes-and-jumps.md L1). Hand-derived: the test theme sets
//! mono 10, so "AB" is 12 wide and 12.5 high.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::geom::labels::point_along;
use geom_common::*;

const TWO: &str = "elements:
  a:
    type: box
    at: [0, 0]
    size: [100, 60]
  b:
    type: box
    at: [200, 0]
    size: [100, 60]
  b2:
    type: box
    at: [200, 100]
    size: [100, 60]
";

fn label_box(to: &str, route: &str, label: &str) -> (i64, i64, i64, i64) {
    let g = geo(&format!(
        "{TWO}connectors:\n  c:\n    from: a.right\n    to: {to}\n{route}    labels:\n      - text: AB\n{label}"
    ));
    let l = &g.connectors.get("c").unwrap().labels;
    assert_eq!(l.len(), 1);
    tup(&l.first().unwrap().r#box)
}

#[test]
fn the_default_label_is_centered_on_the_middle_of_the_path() {
    assert_eq!(
        label_box("b.left", "", ""),
        (144_000, 23_750, 12_000, 12_500)
    );
}

#[test]
fn start_and_end_sit_on_the_path_ends() {
    assert_eq!(
        label_box("b.left", "", "        at: start\n"),
        (94_000, 23_750, 12_000, 12_500)
    );
    assert_eq!(
        label_box("b.left", "", "        at: end\n"),
        (194_000, 23_750, 12_000, 12_500)
    );
}

#[test]
fn a_fraction_is_taken_along_the_path_length() {
    // 0.25 of 100 = 25 -> (125, 30)
    assert_eq!(
        label_box("b.left", "", "        at: \"0.25\"\n"),
        (119_000, 23_750, 12_000, 12_500)
    );
}

#[test]
fn the_offset_moves_the_box() {
    assert_eq!(
        label_box("b.left", "", "        offset: [0, -10]\n"),
        (144_000, 13_750, 12_000, 12_500)
    );
}

#[test]
fn start_and_end_alignment_pin_a_side_midpoint_to_the_point() {
    assert_eq!(
        label_box("b.left", "", "        align: start\n"),
        (150_000, 23_750, 12_000, 12_500)
    );
    assert_eq!(
        label_box("b.left", "", "        align: end\n"),
        (138_000, 23_750, 12_000, 12_500)
    );
}

#[test]
fn the_middle_of_an_elbow_is_half_the_total_length() {
    // path (100,30) (150,30) (150,130) (200,130): length 200; half = 100 -> (150, 80)
    assert_eq!(
        label_box("b2.left", "", ""),
        (144_000, 73_750, 12_000, 12_500)
    );
}

#[test]
fn a_curve_label_is_at_parameter_t() {
    assert_eq!(
        label_box("b.left", "    route:\n      style: curve\n", ""),
        (144_000, 23_750, 12_000, 12_500)
    );
    // x(t = 0.25) = 122.65625 -> 122.656; the box starts 6 before it.
    assert_eq!(
        label_box(
            "b.left",
            "    route:\n      style: curve\n",
            "        at: \"0.25\"\n"
        ),
        (116_656, 23_750, 12_000, 12_500)
    );
}

#[test]
fn point_along_walks_the_polyline_by_length() {
    let p = [[0, 0], [100_000, 0], [100_000, 100_000]];
    assert_eq!(point_along(&p, 0), [0, 0]);
    assert_eq!(point_along(&p, 250), [50_000, 0]);
    assert_eq!(point_along(&p, 500), [100_000, 0]);
    assert_eq!(point_along(&p, 750), [100_000, 50_000]);
    assert_eq!(point_along(&p, 1000), [100_000, 100_000]);
}

#[test]
fn a_diagonal_segment_is_measured_with_a_rounded_square_root() {
    // length round(sqrt(30^2 + 40^2)) = 50; the point at half is (15, 20)
    assert_eq!(
        point_along(&[[0, 0], [30_000, 40_000]], 500),
        [15_000, 20_000]
    );
}

#[test]
fn labels_grow_the_auto_canvas() {
    // offset -100: the box top is 30 - 100 - 6.25 = -76.25; with the 16 margin the canvas top
    // is -92.25 and its height reaches the elements' bottom (160) + 16.
    let g = geo(&format!(
        "{TWO}connectors:\n  c:\n    from: a.right\n    to: b.left\n    labels:\n      - text: AB\n        offset: [0, -100]\n"
    ));
    assert_eq!(g.canvas.y.thousandths(), -92_250);
    assert_eq!(g.canvas.h.thousandths(), 160_000 + 16_000 + 92_250);
}
