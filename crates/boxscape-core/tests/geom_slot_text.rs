//! Vertical slot text, the crossing of containers and the overflow message (feature 005, FR-056 to
//! FR-058, contracts/swim-lanes.md). Expected values are derived by hand: a mono glyph is 6 wide and a
//! line 12.5 high at size 10.
#![allow(clippy::unwrap_used, clippy::pedantic)]

mod geom_common;

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use geom_common::{THEME, geo_raw, resolution_raw};

/// The test theme plus a lane header that reads vertically and is centered along the lane.
const VERTICAL: &str = "theme: v
version: 1
containers:
  lane:
    header:
      placement: left
      size: 40
      direction: column
      align: center
";

fn lane_geometry(header_theme: &str) -> boxscape_core::geom::result::ResolvedGeometry {
    let doc = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t.theme.yaml\n  - ./v.theme.yaml\nelements:\n  c:\n    type: container\n    kind: lane\n    at: [0, 0]\n    anchor: [start, start]\n    size: [100, 200]\n    slots:\n      header: Hi\n";
    let r = InMemoryResolver::new()
        .with_theme("./t.theme.yaml", THEME)
        .with_theme("./v.theme.yaml", header_theme);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:#?}", l.diagnostics);
    resolve(&l, &Limits::default()).geometry.unwrap()
}

fn n(v: boxscape_core::value::Num) -> i64 {
    v.thousandths()
}

#[test]
fn a_column_slot_is_turned_and_centered_in_its_band() {
    // "Hi" is 12 wide and 12.5 high unturned, so the turned block covers 12.5 x 12. The band is the
    // 40-wide left edge (0, 0, 40, 200): x = (40 - 12.5) / 2 = 13.75, y = (200 - 12) / 2 = 94.
    let g = lane_geometry(VERTICAL);
    let slot = &g.elements["c"].slots["header"];
    assert_eq!(
        (
            n(slot.r#box.x),
            n(slot.r#box.y),
            n(slot.r#box.w),
            n(slot.r#box.h)
        ),
        (0, 0, 40_000, 200_000)
    );
    let t = slot.text.as_ref().unwrap();
    assert_eq!(t.rotate, 270);
    assert_eq!((n(t.at.x), n(t.at.y)), (13_750, 94_000));
    assert_eq!((n(t.width), n(t.height)), (12_000, 12_500));
}

#[test]
fn asymmetric_padding_centers_slot_text_in_the_inner_band() {
    let theme = format!("{VERTICAL}      padding: [2, 6, 10, 2]\n");
    let geometry = lane_geometry(&theme);
    let header = &geometry.elements["c"].slots["header"];
    let text = header.text.as_ref().unwrap();
    assert_eq!((n(header.r#box.w), n(header.r#box.h)), (40_000, 200_000));
    assert_eq!((n(text.at.x), n(text.at.y)), (11_750, 90_000));
}

#[test]
fn a_row_slot_is_not_turned() {
    let g = lane_geometry(&VERTICAL.replace("direction: column", "direction: row"));
    let t = g.elements["c"].slots["header"].text.as_ref().unwrap();
    assert_eq!(t.rotate, 0);
    assert_eq!((n(t.width), n(t.height)), (12_000, 12_500));
}

const LANES: &str = "elements:
  top:
    type: container
    at: [0, 0]
    anchor: [start, start]
    size: [100, 40]
    children:
      a:
        type: box
        at: [10, 10]
        anchor: [start, start]
        size: [20, 20]
  middle:
    type: container
    at: [0, 40]
    anchor: [start, start]
    size: [100, 40]
  bottom:
    type: container
    at: [0, 80]
    anchor: [start, start]
    size: [100, 40]
    children:
      b:
        type: box
        at: [10, 10]
        anchor: [start, start]
        size: [20, 20]
connectors:
  c:
    from: a.bottom
    to: b.top
";

fn codes(body: &str) -> Vec<String> {
    resolution_raw(body)
        .diagnostics
        .iter()
        .map(|d| d.code.clone())
        .collect()
}

#[test]
fn a_connector_may_cross_a_container_it_is_not_attached_to() {
    assert!(
        !codes(LANES).contains(&"route.crosses_element".to_string()),
        "{:?}",
        codes(LANES)
    );
}

#[test]
fn a_connector_still_warns_for_a_box_it_crosses() {
    let body = LANES.replace(
        "  middle:\n    type: container\n    at: [0, 40]\n    anchor: [start, start]\n    size: [100, 40]\n",
        "  middle:\n    type: container\n    at: [0, 40]\n    anchor: [start, start]\n    size: [100, 40]\n    children:\n      m:\n        type: box\n        at: [0, 0]\n        anchor: [start, start]\n        size: [40, 40]\n",
    );
    assert!(codes(&body).contains(&"route.crosses_element".to_string()));
}

#[test]
fn the_overflow_warning_gives_the_extents() {
    // b spans x 40..80, y 0..20 in a content box of 50 x 50.
    let r = resolution_raw(
        "elements:\n  c:\n    type: container\n    size: [50, 50]\n    at: [0, 0]\n    anchor: [start, start]\n    layout:\n      mode: none\n    children:\n      b:\n        type: box\n        at: [40, 0]\n        anchor: [start, start]\n        size: [40, 20]\n",
    );
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "layout.overflow")
        .unwrap();
    assert_eq!(
        d.message,
        "'b' extends outside the content box of 'c': it spans x 40 to 80 and y 0 to 20, but the content box is 50 by 50."
    );
    let _ = geo_raw;
}
