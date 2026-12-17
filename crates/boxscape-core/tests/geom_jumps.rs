//! Line jumps (contracts/routes-and-jumps.md J1). Hand-derived.
//!
//! `h` runs right from p.right (100, 50) to q.left (300, 50); `v` runs down from (200, -60) to
//! (200, 120). They cross at (200, 50), strictly inside both.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use geom_common::*;

const BASE: &str = "elements:
  p:
    type: box
    at: [0, 20]
    size: [100, 60]
  q:
    type: box
    at: [300, 20]
    size: [100, 60]
  r:
    type: box
    at: [180, -80]
    size: [40, 20]
  t:
    type: box
    at: [180, 120]
    size: [40, 20]
";

fn doc(h: &str, v: &str) -> String {
    format!(
        "{BASE}connectors:\n  h:\n    from: p.right\n    to: q.left\n{h}  v:\n    from: r.bottom\n    to: t.top\n{v}"
    )
}

/// `(segment, from, to, size, shape, merged)` of a connector's hops, in du for the spans.
fn hops(body: &str, id: &str) -> Vec<(usize, i64, i64, i64, String, bool)> {
    let g = geo(body);
    g.connectors
        .get(id)
        .unwrap()
        .hops
        .iter()
        .map(|h| {
            (
                h.segment,
                h.from.thousandths(),
                h.to.thousandths(),
                h.size.thousandths(),
                h.shape.clone(),
                h.merged,
            )
        })
        .collect()
}

fn arc(seg: usize, from: i64, to: i64) -> (usize, i64, i64, i64, String, bool) {
    (seg, from, to, 6_000, "arc".to_string(), false)
}

#[test]
fn by_default_the_horizontal_segment_hops_over_the_vertical() {
    let b = doc("", "");
    assert_eq!(hops(&b, "h"), vec![arc(0, 197_000, 203_000)]);
    assert!(hops(&b, "v").is_empty());
}

#[test]
fn declaration_order_changes_nothing() {
    let swapped = format!(
        "{BASE}connectors:\n  v:\n    from: r.bottom\n    to: t.top\n  h:\n    from: p.right\n    to: q.left\n"
    );
    assert_eq!(hops(&swapped, "h"), hops(&doc("", ""), "h"));
    assert!(hops(&swapped, "v").is_empty());
}

#[test]
fn over_makes_the_vertical_hop() {
    let b = doc("", "    jumps: over\n");
    assert!(hops(&b, "h").is_empty());
    assert_eq!(hops(&b, "v"), vec![arc(0, 47_000, 53_000)]);
}

#[test]
fn under_on_the_horizontal_makes_the_vertical_hop() {
    let b = doc("    jumps: under\n", "");
    assert!(hops(&b, "h").is_empty());
    assert_eq!(hops(&b, "v"), vec![arc(0, 47_000, 53_000)]);
}

#[test]
fn agreeing_requests_decide() {
    let b = doc("    jumps: over\n", "    jumps: under\n");
    assert_eq!(hops(&b, "h"), vec![arc(0, 197_000, 203_000)]);
    let b = doc("    jumps: under\n", "    jumps: over\n");
    assert_eq!(hops(&b, "v"), vec![arc(0, 47_000, 53_000)]);
}

#[test]
fn conflicting_requests_go_to_the_smaller_id() {
    for (h, v) in [("over", "over"), ("under", "under")] {
        let b = doc(&format!("    jumps: {h}\n"), &format!("    jumps: {v}\n"));
        // h < v
        assert_eq!(hops(&b, "h"), vec![arc(0, 197_000, 203_000)]);
        assert!(hops(&b, "v").is_empty());
    }
}

#[test]
fn none_means_neither_hops_nor_is_hopped() {
    for (h, v) in [("    jumps: none\n", ""), ("", "    jumps: none\n")] {
        let b = doc(h, v);
        assert!(hops(&b, "h").is_empty());
        assert!(hops(&b, "v").is_empty());
    }
}

#[test]
fn a_t_junction_does_not_hop() {
    // v ends on h's line: t2 top is (200, 50)
    let b = "elements:
  p:
    type: box
    at: [0, 20]
    size: [100, 60]
  q:
    type: box
    at: [300, 20]
    size: [100, 60]
  r:
    type: box
    at: [180, -80]
    size: [40, 20]
  t:
    type: box
    at: [180, 50]
    size: [40, 20]
connectors:
  h:
    from: p.right
    to: q.left
  v:
    from: r.bottom
    to: t.top
";
    assert!(hops(b, "h").is_empty());
    assert!(hops(b, "v").is_empty());
}

#[test]
fn curves_and_diagonals_never_hop_or_are_hopped() {
    let curve = doc("", "    route:\n      style: curve\n");
    assert!(hops(&curve, "h").is_empty());
    assert!(hops(&curve, "v").is_empty());
    let diagonal = doc("    route:\n      style: straight\n", "").replace(
        "from: p.right\n    to: q.left\n    route:\n      style: straight\n",
        "from: p.bottom\n    to: q.left\n    route:\n      style: straight\n",
    );
    assert!(hops(&diagonal, "h").is_empty());
    assert!(hops(&diagonal, "v").is_empty());
}

#[test]
fn the_span_is_the_crossing_plus_and_minus_half_the_size() {
    // size 7: half = 3.5 exactly
    let b = doc("    style:\n      jump.size: 7\n", "");
    assert_eq!(
        hops(&b, "h"),
        vec![(0, 196_500, 203_500, 7_000, "arc".to_string(), false)]
    );
}

#[test]
fn half_the_size_rounds_half_away_from_zero() {
    // size 7.001: half = 3500.5 thousandths -> 3501
    let b = doc("    style:\n      jump.size: 7.001\n", "");
    assert_eq!(
        hops(&b, "h"),
        vec![(0, 196_499, 203_501, 7_001, "arc".to_string(), false)]
    );
}

#[test]
fn shape_and_size_come_from_the_hopping_connectors_style() {
    let b = doc(
        "    style:\n      jump.shape: square\n      jump.size: 10\n",
        "",
    );
    assert_eq!(
        hops(&b, "h"),
        vec![(0, 195_000, 205_000, 10_000, "square".to_string(), false)]
    );
}

fn two_verticals(second_x: i64) -> String {
    // v2 crosses h at x = second_x (its element is centered there).
    format!(
        "{BASE}  r2:\n    type: box\n    at: [{rx}, -80]\n    size: [40, 20]\n  t2:\n    type: box\n    at: [{rx}, 120]\n    size: [40, 20]\nconnectors:\n  h:\n    from: p.right\n    to: q.left\n  v:\n    from: r.bottom\n    to: t.top\n  v2:\n    from: r2.bottom\n    to: t2.top\n",
        rx = second_x - 20
    )
}

#[test]
fn overlapping_hops_merge() {
    // spans [197, 203] and [201, 207] -> one hop [197, 207]
    assert_eq!(
        hops(&two_verticals(204), "h"),
        vec![(0, 197_000, 207_000, 6_000, "arc".to_string(), true)]
    );
}

#[test]
fn touching_hops_merge() {
    // [197, 203] and [203, 209]
    assert_eq!(
        hops(&two_verticals(206), "h"),
        vec![(0, 197_000, 209_000, 6_000, "arc".to_string(), true)]
    );
}

#[test]
fn separate_hops_stay_separate() {
    // [197, 203] and [207, 213]
    assert_eq!(
        hops(&two_verticals(210), "h"),
        vec![arc(0, 197_000, 203_000), arc(0, 207_000, 213_000)]
    );
}

/// h is a Z: (100,50) (200,50) (200,150) (300,150); a vertical at x crosses its first segment.
fn bend_doc(x: i64) -> String {
    format!(
        "elements:\n  p:\n    type: box\n    at: [0, 20]\n    size: [100, 60]\n  q:\n    type: box\n    at: [300, 120]\n    size: [100, 60]\n  r:\n    type: box\n    at: [{rx}, -80]\n    size: [40, 20]\n  t:\n    type: box\n    at: [{rx}, 100]\n    size: [40, 20]\nconnectors:\n  h:\n    from: p.right\n    to: q.left\n  v:\n    from: r.bottom\n    to: t.top\n",
        rx = x - 20
    )
}

#[test]
fn a_hop_closer_than_its_size_to_a_bend_is_omitted() {
    // crossing at 195: the span [192, 198] ends 2 before the bend at x = 200
    assert!(hops(&bend_doc(195), "h").is_empty());
}

#[test]
fn a_hop_far_enough_from_a_bend_is_kept() {
    // crossing at 185: the span [182, 188] ends 12 before the bend
    assert_eq!(hops(&bend_doc(185), "h"), vec![arc(0, 182_000, 188_000)]);
}

fn marker_doc(x: i64) -> String {
    format!(
        "elements:\n  p:\n    type: box\n    at: [0, 20]\n    size: [100, 60]\n  q:\n    type: box\n    at: [300, 20]\n    size: [100, 60]\n  r:\n    type: box\n    at: [{rx}, -80]\n    size: [40, 20]\n  t:\n    type: box\n    at: [{rx}, 120]\n    size: [40, 20]\nconnectors:\n  h:\n    from: p.right\n    to: q.left\n    ends:\n      to: arrow\n  v:\n    from: r.bottom\n    to: t.top\n",
        rx = x - 20
    )
}

#[test]
fn a_hop_near_an_end_marker_base_is_omitted() {
    // the arrow base is (292, 50); the span [287, 293] contains it
    assert!(hops(&marker_doc(290), "h").is_empty());
    // span [267, 273] is 19 away
    assert_eq!(hops(&marker_doc(270), "h"), vec![arc(0, 267_000, 273_000)]);
}

fn label_doc(x: i64) -> String {
    format!(
        "elements:\n  p:\n    type: box\n    at: [0, 20]\n    size: [100, 60]\n  q:\n    type: box\n    at: [300, 20]\n    size: [100, 60]\n  r:\n    type: box\n    at: [{rx}, -80]\n    size: [40, 20]\n  t:\n    type: box\n    at: [{rx}, 120]\n    size: [40, 20]\nconnectors:\n  h:\n    from: p.right\n    to: q.left\n    labels:\n      - text: AB\n  v:\n    from: r.bottom\n    to: t.top\n",
        rx = x - 20
    )
}

#[test]
fn a_hop_under_a_label_box_is_omitted() {
    // the label box spans x 194 .. 206, y 43.75 .. 56.25 around (200, 50)
    assert!(hops(&label_doc(200), "h").is_empty());
    // span [187, 193] stops short of it
    assert_eq!(hops(&label_doc(190), "h"), vec![arc(0, 187_000, 193_000)]);
}
