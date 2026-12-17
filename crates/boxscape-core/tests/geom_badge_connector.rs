//! Connectors and badges (feature 006, FR-015, FR-016, FR-016a, SC-003; contracts/badge-connectors.md).
//!
//! Setup: box `a` 160 x 40 at the origin with a `top-right` badge "3": a 10 x 16.5 pill (radius 5)
//! centered on the corner (160, 0), so it spans x 155 to 165 and y -8.25 to 8.25.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::pedantic)]

mod geom_common;

use boxscape_core::geom::result::Point;
use geom_common::*;

fn doc(connectors: &str) -> String {
    format!(
        "elements:
  a:
    type: box
    at: [0, 0]
    anchor: [start, start]
    size: [160, 40]
    badge: \"3\"
  b:
    type: box
    at: [300, 0]
    anchor: [start, start]
    size: [160, 40]
  up:
    type: box
    at: [0, -200]
    anchor: [start, start]
    size: [160, 40]
connectors:
{connectors}"
    )
}

fn pt(p: &Point) -> (i64, i64) {
    (p.x.thousandths(), p.y.thousandths())
}

#[test]
fn an_end_at_the_badged_corner_stops_at_the_pill_from_the_right() {
    // The other end is to the right (dx 140 > dy 20), so the end approaches from the right: the
    // pill's right edge at y = 0 is x = 165 (the straight part spans y -3.25 to 3.25).
    let g = geo_raw(&doc("  c:\n    from: a.top-right\n    to: b.left\n"));
    let c = &g.connectors["c"];
    assert_eq!(pt(&c.start.point), (165_000, 0));
    assert_eq!(pt(&c.path[0].from), (165_000, 0));
    // The attachment's side and fraction are those of the anchor (fraction 0 along the right side).
    assert_eq!(c.start.fraction.thousandths(), 0);
}

#[test]
fn an_end_approaching_from_above_stops_at_the_top_of_the_pill() {
    // `up` is above: the end approaches from the top. At x = 160 the pill's top edge is y = -8.25.
    let g = geo_raw(&doc("  c:\n    from: a.top-right\n    to: up.bottom\n"));
    assert_eq!(pt(&g.connectors["c"].start.point), (160_000, -8_250));
}

#[test]
fn the_published_anchors_do_not_change() {
    let g = geo_raw(&doc("  c:\n    from: a.top-right\n    to: b.left\n"));
    assert_eq!(pt(&g.elements["a"].anchors["top-right"]), (160_000, 0));
}

#[test]
fn an_end_not_under_a_badge_is_unchanged() {
    let g = geo_raw(&doc("  c:\n    from: a.right\n    to: b.left\n"));
    assert_eq!(pt(&g.connectors["c"].start.point), (160_000, 20_000));
}

#[test]
fn no_published_end_lies_inside_the_pill_from_any_side() {
    // SC-003: approach the badged corner from each of the four sides.
    let others = [("b.left", "at: [300, 0]"), ("up.bottom", "at: [0, -200]")];
    for (to, _) in others {
        let g = geo_raw(&doc(&format!(
            "  c:\n    from: a.top-right\n    to: {to}\n"
        )));
        let p = pt(&g.connectors["c"].start.point);
        let inside = p.0 > 155_000 && p.0 < 165_000 && p.1 > -8_250 && p.1 < 8_250;
        assert!(!inside, "{to}: {p:?}");
    }
    // From the left and below: a box to the left of and below `a`.
    for (at, to) in [("[-300, 0]", "l.right"), ("[0, 200]", "l.top")] {
        let body = format!(
            "{}  l:\n    type: box\n    at: {at}\n    anchor: [start, start]\n    size: [100, 40]\n",
            ""
        );
        let doc = doc(&format!("  c:\n    from: a.top-right\n    to: {to}\n"));
        let doc = doc.replacen("connectors:", &format!("{body}connectors:"), 1);
        let g = geo_raw(&doc);
        let p = pt(&g.connectors["c"].start.point);
        let inside = p.0 > 155_000 && p.0 < 165_000 && p.1 > -8_250 && p.1 < 8_250;
        assert!(!inside, "{to}: {p:?}");
    }
}

#[test]
fn a_route_across_a_foreign_badge_warns_but_the_owners_own_ends_do_not() {
    let own = resolution_raw(&doc("  c:\n    from: a.top-right\n    to: b.left\n"));
    assert!(
        !own.diagnostics
            .iter()
            .any(|d| d.code == "route.crosses_element"),
        "{:?}",
        own.diagnostics
    );
    // A straight line along y = -5 passes through a's badge (y -8.25 to 8.25) but not a (from y 0).
    let body = "  l:\n    type: box\n    at: [-200, -15]\n    anchor: [start, start]\n    size: [100, 20]\n";
    let d = doc("  c:\n    from: l.right\n    to: m.left\n    route:\n      style: straight\n")
        .replacen("connectors:", &format!("{body}  m:\n    type: box\n    at: [300, -15]\n    anchor: [start, start]\n    size: [100, 20]\nconnectors:"), 1);
    let r = resolution_raw(&d);
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.code == "route.crosses_element"
                && d.message.contains("top-right badge of element 'a'")),
        "{:?}",
        r.diagnostics
    );
}
