//! End marker outlines (contracts/markers.md M1 to M5). Hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::geom::markers::{Fill, Part, extent, outline};
use boxscape_core::model::connector::Marker;
use boxscape_core::model::connector::Side::{Bottom, Left, Right, Top};

fn poly(p: &Part) -> Vec<[i64; 2]> {
    match p {
        Part::Polygon { points, .. } | Part::Polyline { points } => points.clone(),
        Part::Circle { .. } => panic!("circle"),
    }
}

#[test]
fn an_arrow_pointing_right_at_size_8() {
    let o = outline(Marker::Arrow, [100_000, 30_000], Right, 8_000).unwrap();
    assert_eq!(o.parts.len(), 1);
    assert_eq!(
        poly(&o.parts[0]),
        vec![[100_000, 30_000], [92_000, 26_000], [92_000, 34_000]]
    );
    assert_eq!(o.base, [92_000, 30_000]);
}

#[test]
fn rotation_is_exact_in_the_four_directions() {
    // down: (x, y) -> (-y, x)
    let d = outline(Marker::Arrow, [50_000, 60_000], Bottom, 8_000).unwrap();
    assert_eq!(
        poly(&d.parts[0]),
        vec![[50_000, 60_000], [54_000, 52_000], [46_000, 52_000]]
    );
    assert_eq!(d.base, [50_000, 52_000]);
    // left: (x, y) -> (-x, -y)
    let l = outline(Marker::Arrow, [0, 30_000], Left, 8_000).unwrap();
    assert_eq!(
        poly(&l.parts[0]),
        vec![[0, 30_000], [8_000, 34_000], [8_000, 26_000]]
    );
    assert_eq!(l.base, [8_000, 30_000]);
    // up: (x, y) -> (y, -x)
    let u = outline(Marker::Arrow, [60_000, 0], Top, 8_000).unwrap();
    assert_eq!(
        poly(&u.parts[0]),
        vec![[60_000, 0], [56_000, 8_000], [64_000, 8_000]]
    );
    assert_eq!(u.base, [60_000, 8_000]);
}

#[test]
fn the_size_scales_every_coordinate() {
    let a = outline(Marker::Arrow, [0, 0], Right, 4_000).unwrap();
    assert_eq!(
        poly(&a.parts[0]),
        vec![[0, 0], [-4_000, -2_000], [-4_000, 2_000]]
    );
    let b = outline(Marker::Arrow, [0, 0], Right, 12_000).unwrap();
    assert_eq!(
        poly(&b.parts[0]),
        vec![[0, 0], [-12_000, -6_000], [-12_000, 6_000]]
    );
}

#[test]
fn scaling_rounds_half_away_from_zero() {
    // s = 4001: -1000 -> -4001, -500 -> -2000.5 -> -2001, 500 -> 2000.5 -> 2001
    let a = outline(Marker::Arrow, [0, 0], Right, 4_001).unwrap();
    assert_eq!(
        poly(&a.parts[0]),
        vec![[0, 0], [-4_001, -2_001], [-4_001, 2_001]]
    );
}

#[test]
fn the_catalog_shapes_and_bases() {
    let at = [100_000, 30_000];
    let get = |m| outline(m, at, Right, 8_000).unwrap();
    let pts = |m| poly(&get(m).parts[0]);

    assert_eq!(get(Marker::ArrowOpen).base, [92_000, 30_000]);
    assert_eq!(
        pts(Marker::Vee),
        vec![[92_000, 26_000], [100_000, 30_000], [92_000, 34_000]]
    );
    assert_eq!(get(Marker::Vee).base, [100_000, 30_000]);
    assert_eq!(
        pts(Marker::Stealth),
        vec![
            [100_000, 30_000],
            [92_000, 26_000],
            [94_400, 30_000],
            [92_000, 34_000]
        ]
    );
    assert_eq!(get(Marker::Stealth).base, [94_400, 30_000]);
    assert_eq!(
        pts(Marker::Chevron),
        vec![[95_200, 26_000], [100_000, 30_000], [95_200, 34_000]]
    );
    assert_eq!(get(Marker::Chevron).base, [100_000, 30_000]);
    let dc = get(Marker::DoubleChevron);
    assert_eq!(
        poly(&dc.parts[0]),
        vec![[91_200, 26_000], [96_000, 30_000], [91_200, 34_000]]
    );
    assert_eq!(
        poly(&dc.parts[1]),
        vec![[95_200, 26_000], [100_000, 30_000], [95_200, 34_000]]
    );
    assert_eq!(dc.base, [100_000, 30_000]);
    assert_eq!(
        pts(Marker::Square),
        vec![
            [92_000, 26_000],
            [100_000, 26_000],
            [100_000, 34_000],
            [92_000, 34_000]
        ]
    );
    assert_eq!(get(Marker::Bar).base, [98_000, 30_000]);
    assert_eq!(pts(Marker::Bar), vec![[98_000, 26_000], [98_000, 34_000]]);
    assert_eq!(
        pts(Marker::Diamond),
        vec![
            [100_000, 30_000],
            [96_000, 26_000],
            [92_000, 30_000],
            [96_000, 34_000]
        ]
    );
    assert_eq!(get(Marker::DiamondOpen).base, [92_000, 30_000]);
}

#[test]
fn dot_and_circle_are_circles_with_different_fill() {
    let dot = outline(Marker::Dot, [100_000, 30_000], Right, 8_000).unwrap();
    assert_eq!(
        dot.parts,
        vec![Part::Circle {
            center: [96_000, 30_000],
            radius: 4_000,
            fill: Fill::Line
        }]
    );
    assert_eq!(dot.base, [92_000, 30_000]);
    let ring = outline(Marker::Circle, [100_000, 30_000], Right, 8_000).unwrap();
    assert_eq!(
        ring.parts,
        vec![Part::Circle {
            center: [96_000, 30_000],
            radius: 4_000,
            fill: Fill::None
        }]
    );
}

#[test]
fn fill_follows_the_catalog() {
    let fill = |m| match &outline(m, [0, 0], Right, 8_000).unwrap().parts[0] {
        Part::Polygon { fill, .. } | Part::Circle { fill, .. } => Some(*fill),
        Part::Polyline { .. } => None,
    };
    assert_eq!(fill(Marker::Arrow), Some(Fill::Line));
    assert_eq!(fill(Marker::ArrowOpen), Some(Fill::None));
    assert_eq!(fill(Marker::Stealth), Some(Fill::Line));
    assert_eq!(fill(Marker::Square), Some(Fill::Line));
    assert_eq!(fill(Marker::Diamond), Some(Fill::Line));
    assert_eq!(fill(Marker::DiamondOpen), Some(Fill::None));
    assert_eq!(fill(Marker::Vee), None);
}

#[test]
fn soft_is_an_arrow_with_round_joins() {
    let s = outline(Marker::Soft, [0, 0], Right, 8_000).unwrap();
    match &s.parts[0] {
        Part::Polygon { join, .. } => assert!(*join),
        _ => panic!("polygon"),
    }
}

#[test]
fn none_has_no_outline() {
    assert!(outline(Marker::None, [0, 0], Right, 8_000).is_none());
}

#[test]
fn the_extent_is_the_deepest_point_behind_the_tip() {
    assert_eq!(extent(Marker::Arrow, 8_000), 8_000);
    assert_eq!(extent(Marker::DoubleChevron, 8_000), 8_800);
    assert_eq!(extent(Marker::Bar, 8_000), 2_000);
    assert_eq!(extent(Marker::Vee, 8_000), 8_000);
    assert_eq!(extent(Marker::Dot, 8_000), 8_000);
    assert_eq!(extent(Marker::None, 8_000), 0);
}

// ---- resolved end to end ----

use boxscape_core::geom::result::{MarkerFill, MarkerPart, Point};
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

fn pt(p: &Point) -> [i64; 2] {
    [p.x.thousandths(), p.y.thousandths()]
}

fn polygon(p: &MarkerPart) -> Vec<[i64; 2]> {
    match p {
        MarkerPart::Polygon { points, .. } | MarkerPart::Polyline { points } => {
            points.iter().map(pt).collect()
        }
        MarkerPart::Circle { .. } => panic!("circle"),
    }
}

fn conn(extra: &str) -> boxscape_core::geom::result::ConnectorGeometry {
    let g = geo(&format!(
        "{TWO}connectors:\n  c:\n    from: a.right\n    to: b.left\n{extra}"
    ));
    g.connectors.get("c").unwrap().clone()
}

#[test]
fn the_end_marker_sits_on_the_end_point_pointing_along_the_last_segment() {
    let c = conn("    ends:\n      to: arrow\n");
    let m = c.markers.end.unwrap();
    assert_eq!(m.marker, "arrow");
    assert_eq!(
        polygon(&m.parts[0]),
        vec![[200_000, 30_000], [192_000, 26_000], [192_000, 34_000]]
    );
    assert_eq!(pt(&m.base), [192_000, 30_000]);
    assert!(c.markers.start.is_none());
}

#[test]
fn the_start_marker_points_into_the_start_element() {
    let c = conn("    ends:\n      from: arrow\n");
    let m = c.markers.start.unwrap();
    assert_eq!(
        polygon(&m.parts[0]),
        vec![[100_000, 30_000], [108_000, 34_000], [108_000, 26_000]]
    );
    assert_eq!(pt(&m.base), [108_000, 30_000]);
}

#[test]
fn the_path_is_never_shortened() {
    let plain = conn("");
    let marked = conn("    ends:\n      to: arrow\n");
    assert_eq!(plain.path, marked.path);
}

#[test]
fn marker_size_comes_from_the_style() {
    let c = conn("    style:\n      marker.size: 4\n    ends:\n      to: arrow\n");
    assert_eq!(
        polygon(&c.markers.end.unwrap().parts[0]),
        vec![[200_000, 30_000], [196_000, 28_000], [196_000, 32_000]]
    );
}

#[test]
fn fill_and_join_are_published() {
    let c = conn("    ends:\n      from: soft\n      to: dot\n");
    match &c.markers.start.unwrap().parts[0] {
        MarkerPart::Polygon { fill, join, .. } => {
            assert_eq!(*fill, MarkerFill::Line);
            assert_eq!(join.as_deref(), Some("round"));
        }
        _ => panic!("polygon"),
    }
    match &c.markers.end.unwrap().parts[0] {
        MarkerPart::Circle {
            center,
            radius,
            fill,
        } => {
            assert_eq!(pt(center), [196_000, 30_000]);
            assert_eq!(radius.thousandths(), 4_000);
            assert_eq!(*fill, MarkerFill::Line);
        }
        _ => panic!("circle"),
    }
}

#[test]
fn a_curve_arrives_against_the_ends_outward_direction() {
    let c = conn("    route:\n      style: curve\n    ends:\n      to: arrow\n");
    assert_eq!(
        polygon(&c.markers.end.unwrap().parts[0]),
        vec![[200_000, 30_000], [192_000, 26_000], [192_000, 34_000]]
    );
}

#[test]
fn a_diagonal_arrow_follows_the_line() {
    let g = geo(&format!(
        "{TWO}connectors:\n  c:\n    from: a.bottom\n    to: b.left\n    route:\n      style: straight\n    ends:\n      to: arrow\n"
    ));
    let m = g.connectors.get("c").unwrap().markers.end.clone().unwrap();
    // (50, 60) -> (200, 30) has unit tangent (5, -1) / sqrt(26).
    assert_eq!(
        polygon(&m.parts[0]),
        vec![[200_000, 30_000], [191_371, 27_647], [192_940, 35_491]]
    );
}

#[test]
fn a_diagonal_dot_and_arrow_stay_on_the_corner_to_corner_route() {
    let g = geo("elements:
  a:
    type: box
    at: [0, 0]
    size: [100, 60]
  b:
    type: box
    at: [160, 140]
    size: [100, 60]
connectors:
  c:
    from: a.bottom-right
    to: b.top-left
    route:
      style: straight
    ends:
      from: dot
      to: arrow
");
    let c = &g.connectors["c"];
    // (100, 60) -> (160, 140), length 100 and unit tangent (0.6, 0.8).
    assert_eq!(pt(&c.path[0].from), [100_000, 60_000]);
    assert_eq!(pt(&c.path[0].to), [160_000, 140_000]);
    let start = c.markers.start.as_ref().unwrap();
    let MarkerPart::Circle { center, radius, .. } = &start.parts[0] else {
        panic!("expected a dot");
    };
    assert_eq!(pt(center), [102_400, 63_200]);
    assert_eq!(radius.thousandths(), 4_000);
    assert_eq!(pt(&start.base), [104_800, 66_400]);
    let end = c.markers.end.as_ref().unwrap();
    assert_eq!(pt(&end.base), [155_200, 133_600]);
    assert_eq!(
        polygon(&end.parts[0]),
        vec![[160_000, 140_000], [158_400, 131_200], [152_000, 136_000]]
    );
}

fn codes(body: &str) -> Vec<String> {
    resolution(body)
        .diagnostics
        .iter()
        .map(|d| d.code.clone())
        .collect()
}

#[test]
fn a_final_segment_shorter_than_the_marker_warns_without_shortening() {
    // b starts 5 after a: the segment is 5 long, the arrow reaches back 8.
    let body = "elements:
  a:
    type: box
    at: [0, 0]
    size: [100, 60]
  b:
    type: box
    at: [105, 0]
    size: [100, 60]
connectors:
  c:
    from: a.right
    to: b.left
    ends:
      to: arrow
";
    assert_eq!(codes(body), vec!["route.marker_clearance".to_string()]);
    let g = geo(body);
    assert_eq!(g.connectors.get("c").unwrap().path.len(), 1);
    // no marker, no warning
    assert!(codes(&body.replace("    ends:\n      to: arrow\n", "")).is_empty());
}

#[test]
fn marker_outlines_grow_the_auto_canvas() {
    // a vertical 5-wide path with a huge bar marker (s = 40): the bar spans x = -15 .. 25
    let g = geo("elements:
  a:
    type: box
    at: [0, 100]
    size: [10, 10]
  x:
    type: box
    at: [0, 0]
    size: [10, 10]
connectors:
  c:
    from: a.top
    to: x.bottom
    style:
      marker.size: 40
    ends:
      to: bar
");
    assert_eq!(g.canvas.x.thousandths(), -31_000);
}
