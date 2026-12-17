//! Waypoints, segment pins and route warnings (contracts/routes-and-jumps.md R4). Hand-derived.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

mod geom_common;
use boxscape_core::geom::result::ConnectorGeometry;
use geom_common::*;

/// a (0, 0, 100 x 60) and b (200, 0, 100 x 60); a.right is (100, 30), b.left is (200, 30).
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

/// The polyline as `(x, y)` points in du.
fn poly(c: &ConnectorGeometry) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = Vec::new();
    for s in &c.path {
        if v.is_empty() {
            v.push((s.from.x.thousandths() / 1000, s.from.y.thousandths() / 1000));
        }
        v.push((s.to.x.thousandths() / 1000, s.to.y.thousandths() / 1000));
    }
    v
}

fn route_doc(extra_elements: &str, canvas: &str, route: &str) -> String {
    format!(
        "{canvas}{TWO}{extra_elements}connectors:\n  c:\n    from: a.right\n    to: b.left\n    route:\n{route}"
    )
}

#[test]
fn a_waypoint_is_passed_through_exactly() {
    // first leg leaves along dS (right): (100,30) -> (150,30) -> (150,100); the next leg's first
    // segment is perpendicular to that vertical one: -> (200,100) -> (200,30).
    let g = geo(&route_doc("", "", "      via:\n        - [150, 100]\n"));
    assert_eq!(
        poly(&g.connectors["c"]),
        vec![(100, 30), (150, 30), (150, 100), (200, 100), (200, 30)]
    );
}

#[test]
fn collinear_waypoints_merge_into_one_segment() {
    let g = geo(&route_doc("", "", "      via:\n        - [150, 30]\n"));
    assert_eq!(poly(&g.connectors["c"]), vec![(100, 30), (200, 30)]);
}

#[test]
fn waypoints_may_be_relative_to_other_elements() {
    // [b.left - 50, a.bottom + 20] = (150, 80)
    let g = geo(&route_doc(
        "",
        "",
        "      via:\n        - [b.left - 50, a.bottom + 20]\n",
    ));
    assert_eq!(
        poly(&g.connectors["c"]),
        vec![(100, 30), (150, 30), (150, 80), (200, 80), (200, 30)]
    );
}

/// b2 (200, 100, 100 x 60): the default route from a.right (100, 30) to b2.left (200, 130) is a Z
/// with its vertical segment at m = 150.
fn z(route: &str) -> Vec<(i64, i64)> {
    let doc = format!(
        "canvas:\n  size: [400, 300]\n{TWO}  b2:\n    type: box\n    at: [200, 100]\n    size: [100, 60]\nconnectors:\n  c:\n    from: a.right\n    to: b2.left\n    route:\n{route}"
    );
    let g = geo(&doc);
    poly(g.connectors.get("c").unwrap())
}

#[test]
fn the_default_z_has_its_vertical_segment_at_the_midpoint() {
    assert_eq!(
        z("      style: elbow\n"),
        vec![(100, 30), (150, 30), (150, 130), (200, 130)]
    );
}

#[test]
fn a_fixed_pin_sets_the_segment_coordinate() {
    assert_eq!(
        z("      segments:\n        \"1\": 120\n"),
        vec![(100, 30), (120, 30), (120, 130), (200, 130)]
    );
}

#[test]
fn a_percent_pin_is_a_share_of_the_owning_containers_width() {
    // 30% of the 400 wide canvas
    assert_eq!(
        z("      segments:\n        \"1\": 30%\n"),
        vec![(100, 30), (120, 30), (120, 130), (200, 130)]
    );
}

#[test]
fn a_relative_pin_follows_the_element() {
    assert_eq!(
        z("      segments:\n        \"1\": b2.left - 30\n"),
        vec![(100, 30), (170, 30), (170, 130), (200, 130)]
    );
}

#[test]
fn an_end_relative_pin_measures_from_an_end_point() {
    assert_eq!(
        z("      segments:\n        \"1\": start + 20\n"),
        vec![(100, 30), (120, 30), (120, 130), (200, 130)]
    );
    assert_eq!(
        z("      segments:\n        \"1\": end - 30\n"),
        vec![(100, 30), (170, 30), (170, 130), (200, 130)]
    );
}

#[test]
fn the_first_and_last_segments_stay_on_their_attachments() {
    assert_eq!(
        z("      segments:\n        \"0\": 50\n        \"2\": 50\n"),
        vec![(100, 30), (150, 30), (150, 130), (200, 130)]
    );
}

fn codes(body: &str) -> Vec<String> {
    resolution(body)
        .diagnostics
        .iter()
        .map(|d| d.code.clone())
        .collect()
}

fn straight(obstacle: &str) -> String {
    format!(
        "{TWO}{obstacle}connectors:\n  c:\n    from: a.right\n    to: b.left\n    route:\n      style: straight\n"
    )
}

#[test]
fn a_segment_through_another_element_warns_without_rerouting() {
    let body = straight("  m:\n    type: box\n    at: [120, 10]\n    size: [60, 40]\n");
    assert_eq!(codes(&body), vec!["route.crosses_element".to_string()]);
    let g = geo(&body);
    assert_eq!(poly(&g.connectors["c"]), vec![(100, 30), (200, 30)]);
}

#[test]
fn touching_an_edge_is_not_crossing() {
    // m's top edge lies on the line y = 30
    let body = straight("  m:\n    type: box\n    at: [120, 30]\n    size: [60, 20]\n");
    assert!(codes(&body).is_empty());
}

#[test]
fn endpoints_and_ancestors_are_never_crossed() {
    let body = "elements:
  g:
    type: container
    at: [0, 0]
    size: [400, 100]
    children:
      x:
        type: box
        at: [10, 10]
        size: [40, 20]
      y:
        type: box
        at: [300, 10]
        size: [40, 20]
connectors:
  c:
    from: x.right
    to: y.left
";
    assert!(codes(body).is_empty());
}

#[test]
fn collinear_overlap_of_two_connectors_warns_once() {
    let body = format!(
        "{TWO}connectors:\n  c1:\n    from: a.right@0.5\n    to: b.left@0.5\n  c2:\n    from: a.right@0.5\n    to: b.left@0.5\n"
    );
    assert_eq!(codes(&body), vec!["route.overlap".to_string()]);
}

#[test]
fn parallel_spaced_connectors_do_not_overlap() {
    let body = format!(
        "{TWO}connectors:\n  c1:\n    from: a.right\n    to: b.left\n  c2:\n    from: a.right\n    to: b.left\n"
    );
    assert!(codes(&body).is_empty());
}
