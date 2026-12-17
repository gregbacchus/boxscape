//! Connector attachment, spacing and the basic route styles resolved end to end
//! (contracts/anchors-and-spacing.md A3 to A5, routes-and-jumps.md R2, R5). Hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::geom::result::{ConnectorGeometry, Point};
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
";

fn doc(connectors: &str) -> String {
    format!("{TWO}connectors:\n{connectors}")
}

fn pt(p: &Point) -> (i64, i64) {
    (p.x.thousandths(), p.y.thousandths())
}

fn path(c: &ConnectorGeometry) -> Vec<((i64, i64), (i64, i64))> {
    c.path.iter().map(|s| (pt(&s.from), pt(&s.to))).collect()
}

#[test]
fn one_bare_side_end_lands_at_the_midpoint() {
    let g = geo(&doc("  c:\n    from: a.right\n    to: b.left\n"));
    let c = &g.connectors["c"];
    assert_eq!(pt(&c.start.point), (100_000, 30_000));
    assert_eq!(pt(&c.end.point), (200_000, 30_000));
    assert_eq!(c.start.fraction.thousandths(), 500);
    assert!(c.start.spaced);
    assert_eq!(c.owner, "root");
    assert_eq!(path(c), vec![((100_000, 30_000), (200_000, 30_000))]);
}

#[test]
fn three_connectors_on_one_side_are_spread_in_id_order() {
    let g = geo(&doc(
        "  c1:\n    from: a.right\n    to: b.left\n  c2:\n    from: a.right\n    to: b.left\n  c3:\n    from: a.right\n    to: b.left\n",
    ));
    let ys: Vec<i64> = ["c1", "c2", "c3"]
        .iter()
        .map(|id| pt(&g.connectors[*id].start.point).1)
        .collect();
    assert_eq!(ys, vec![15_000, 30_000, 45_000]);
    let fr: Vec<i64> = ["c1", "c2", "c3"]
        .iter()
        .map(|id| g.connectors[*id].end.fraction.thousandths())
        .collect();
    assert_eq!(fr, vec![250, 500, 750]);
}

#[test]
fn an_explicit_fraction_never_moves_and_spaced_ends_use_the_rest() {
    let g = geo(&doc(
        "  c1:\n    from: a.right@0.5\n    to: b.left\n  c2:\n    from: a.right\n    to: b.left\n",
    ));
    let c1 = &g.connectors["c1"];
    assert_eq!(pt(&c1.start.point), (100_000, 30_000));
    assert!(!c1.start.spaced);
    // explicit 500 leaves [0,500] and [500,1000]; one spaced end -> equal remainders -> lower
    let c2 = &g.connectors["c2"];
    assert_eq!(c2.start.fraction.thousandths(), 250);
    assert_eq!(pt(&c2.start.point), (100_000, 15_000));
    assert!(c2.start.spaced);
}

#[test]
fn equal_explicit_fractions_share_one_point() {
    let g = geo(&doc(
        "  c1:\n    from: a.right@0.5\n    to: b.left\n  c2:\n    from: a.right@0.5\n    to: b.left\n",
    ));
    assert_eq!(
        pt(&g.connectors["c1"].start.point),
        pt(&g.connectors["c2"].start.point)
    );
}

#[test]
fn an_unnamed_side_follows_the_dominant_axis() {
    let g = geo(&doc("  c:\n    from: a\n    to: b\n"));
    let c = &g.connectors["c"];
    assert_eq!((c.start.side, c.end.side), (side("right"), side("left")));
    assert_eq!(pt(&c.start.point), (100_000, 30_000));
}

fn side(s: &str) -> boxscape_core::model::connector::Side {
    use boxscape_core::model::connector::Side;
    Side::ALL.into_iter().find(|x| x.as_str() == s).unwrap()
}

#[test]
fn a_self_loop_uses_the_right_side_with_start_before_end() {
    let g = geo(&doc("  c:\n    from: a\n    to: a\n"));
    let c = &g.connectors["c"];
    // 60 * 0.333 = 19.98, 60 * 0.667 = 40.02; the U runs 16 past the right edge.
    assert_eq!(
        path(c),
        vec![
            ((100_000, 19_980), (116_000, 19_980)),
            ((116_000, 19_980), (116_000, 40_020)),
            ((116_000, 40_020), (100_000, 40_020)),
        ]
    );
}

#[test]
fn a_straight_route_is_one_segment() {
    let g = geo(&doc(
        "  c:\n    from: a.bottom\n    to: b.left\n    route:\n      style: straight\n",
    ));
    let c = &g.connectors["c"];
    assert_eq!(path(c), vec![((50_000, 60_000), (200_000, 30_000))]);
}

#[test]
fn a_curve_stores_exact_control_points() {
    let g = geo(&doc(
        "  c:\n    from: a.right\n    to: b.left\n    route:\n      style: curve\n",
    ));
    let c = &g.connectors["c"];
    assert!(c.path.is_empty());
    let k = c.curve.unwrap();
    // d = round((100 + 0) / 4) = 25
    assert_eq!(pt(&k.p0), (100_000, 30_000));
    assert_eq!(pt(&k.p1), (125_000, 30_000));
    assert_eq!(pt(&k.p2), (175_000, 30_000));
    assert_eq!(pt(&k.p3), (200_000, 30_000));
}

#[test]
fn coordinates_are_in_the_owning_containers_space() {
    // g's content origin is (50 + 10, 50 + 10); x spans abs 60..100, y spans abs 160..200.
    let g = geo("elements:
  g:
    type: container
    at: [50, 50]
    size: [200, 100]
    padding: 10
    children:
      x:
        type: box
        at: [0, 0]
        size: [40, 20]
      y:
        type: box
        at: [100, 0]
        size: [40, 20]
connectors:
  c:
    from: x.right
    to: y.left
");
    let c = &g.connectors["c"];
    assert_eq!(c.owner, "g");
    assert_eq!(path(c), vec![((40_000, 10_000), (100_000, 10_000))]);
}

#[test]
fn the_owner_is_the_root_when_the_ends_are_in_different_containers() {
    let g = geo("elements:
  g1:
    type: container
    at: [0, 0]
    size: [100, 100]
    children:
      x:
        type: box
        at: [0, 0]
        size: [40, 20]
  g2:
    type: container
    at: [200, 0]
    size: [100, 100]
    children:
      y:
        type: box
        at: [0, 0]
        size: [40, 20]
connectors:
  c:
    from: x.right
    to: y.left
");
    assert_eq!(g.connectors["c"].owner, "root");
    assert_eq!(
        path(&g.connectors["c"]),
        vec![((40_000, 10_000), (200_000, 10_000))]
    );
}

#[test]
fn the_auto_canvas_includes_routes() {
    // b's self-loop runs to x = 316; with the 16 margin the canvas spans -16 .. 332.
    let g = geo(&doc("  c:\n    from: b\n    to: b\n"));
    assert_eq!(tup(&g.canvas), (-16_000, -16_000, 348_000, 92_000));
}

#[test]
fn route_stub_sets_how_far_a_route_leaves_its_end() {
    let g = geo(&doc(
        "  c:\n    from: a\n    to: a\n    style:\n      route.stub: 24\n",
    ));
    // the U now runs 24 past the right edge
    assert_eq!(pt(&g.connectors["c"].path[0].to), (124_000, 19_980));
}

fn coincident_doc(f1: &str, f2: &str) -> String {
    format!(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    size: [100, 40]\n  b:\n    type: box\n    at: [0, 200]\n    size: [100, 40]\n  c:\n    type: box\n    at: [200, 200]\n    size: [100, 40]\nconnectors:\n  c1:\n    from: a.top@{f1}\n    to: b\n  c2:\n    from: a.top@{f2}\n    to: c\n"
    )
}

#[test]
fn nearly_equal_but_unequal_fractions_warn_that_ends_coincide() {
    // 0.5 and 0.501 of a 100-wide side are 0.1 apart: the same point (A5)
    let r = resolution(&coincident_doc("0.5", "0.501"));
    assert!(r.geometry.is_some());
    let hits: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "anchor.coincident")
        .collect();
    assert_eq!(hits.len(), 1, "{:#?}", r.diagnostics);
}

#[test]
fn equal_authored_fractions_share_a_point_without_a_warning() {
    let r = resolution(&coincident_doc("0.5", "0.5"));
    assert!(r.diagnostics.iter().all(|d| d.code != "anchor.coincident"));
}

#[test]
fn well_separated_fractions_do_not_warn() {
    let r = resolution(&coincident_doc("0.25", "0.75"));
    assert!(r.diagnostics.iter().all(|d| d.code != "anchor.coincident"));
}

// A cylinder's visible end face (the top of a `cylinder`, the left of a `cylinder-horizontal`) takes a
// connector at the center of its cap. The far end (`bottom-center`, `right-center`) would be inside the
// plain body, so a connector there ends on the outline instead (feature 005, contracts/cylinders.md C4).
// Cap half-size is round(min(100, 60) / 6) = 10.
fn cylinder_doc(shape: &str, from: &str, to: &str) -> String {
    format!(
        "elements:\n  a:\n    type: box\n    at: [0, 0]\n    size: [100, 60]\n  h:\n    type: box\n    shape: {shape}\n    at: [200, 0]\n    size: [100, 60]\n  z:\n    type: box\n    at: [400, 0]\n    size: [100, 60]\nconnectors:\n  c:\n    from: {from}\n    to: {to}\n"
    )
}

#[test]
fn a_horizontal_cylinder_end_face_takes_a_connector_at_its_cap_center() {
    let g = geo(&cylinder_doc(
        "cylinder-horizontal",
        "a.right",
        "h.left-center",
    ));
    assert_eq!(pt(&g.connectors["c"].end.point), (210_000, 30_000));
}

#[test]
fn a_horizontal_cylinder_far_end_ends_on_the_outline() {
    let g = geo(&cylinder_doc(
        "cylinder-horizontal",
        "h.right-center",
        "z.left",
    ));
    assert_eq!(pt(&g.connectors["c"].start.point), (300_000, 30_000));
}

#[test]
fn a_vertical_cylinder_top_is_the_cap_center_and_the_bottom_is_the_outline() {
    let doc = "elements:\n  v:\n    type: box\n    shape: cylinder\n    at: [0, 100]\n    size: [100, 60]\n  t:\n    type: box\n    at: [0, 0]\n    size: [100, 30]\n  b:\n    type: box\n    at: [0, 260]\n    size: [100, 30]\nconnectors:\n  up:\n    from: t.bottom\n    to: v.top-center\n  down:\n    from: v.bottom-center\n    to: b.top\n";
    let g = geo(doc);
    assert_eq!(pt(&g.connectors["up"].end.point), (50_000, 110_000));
    assert_eq!(pt(&g.connectors["down"].start.point), (50_000, 160_000));
}

#[test]
fn the_cap_center_anchor_is_still_inside_the_shape_for_at() {
    let doc = "elements:\n  h:\n    type: box\n    shape: cylinder-horizontal\n    at: [0, 0]\n    size: [100, 60]\n  m:\n    type: box\n    at: [h.right-center, 100]\n    size: [10, 10]\n";
    let g = geo(doc);
    assert_eq!(bx(&g, "m").0, 90_000);
}
