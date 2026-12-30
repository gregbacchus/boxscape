//! Connector route data: style, waypoints, segments, exit/enter, jumps, end markers, limits (FR-026 to FR-030).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::connector::{Jumps, Marker, RouteStyle};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(conn: &str, limits: &Limits) -> Loaded {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/default@1\nelements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n  c:\n    from: a\n    to: b\n{conn}"
    );
    load(doc.as_bytes(), limits, &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn a_full_route_round_trips_with_all_four_value_forms() {
    let l = run(
        "    route:
      style: elbow
      exit: right
      enter: left
      via:
        - [200, 50]
        - [\"50%\", \"a.bottom + 12\"]
        - [\"start + 20\", \"end - 8\"]
        - [$space.4, \"b.top\"]
      segments:
        0: \"40%\"
        1: \"b.left - 10\"
        2: \"end - 24\"
    ends:
      from: dot
      to: arrow
    jumps: over
    labels:
      - text: start
        at: start
      - text: quarter
        at: 0.25
",
        &Limits::default(),
    );
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
    let d = l.diagram.unwrap();
    let c = d.connectors.values().next().unwrap();
    assert_eq!(c.route.as_ref().unwrap().style, RouteStyle::Elbow);
    assert_eq!(c.route.as_ref().unwrap().via.len(), 4);
    assert_eq!(c.route.as_ref().unwrap().segments.len(), 3);
    assert_eq!(c.jumps, Some(Jumps::Over));
    assert_eq!(c.ends.as_ref().unwrap().to, Some(Marker::Arrow));
    let canon = boxscape_core::canon::canonical_text(&d);
    let again = load(
        canon.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    assert_eq!(again.diagram.unwrap(), d);
}

#[test]
fn every_cataloged_marker_is_accepted() {
    for m in [
        "arrow",
        "arrow-open",
        "vee",
        "stealth",
        "soft",
        "chevron",
        "double-chevron",
        "dot",
        "circle",
        "square",
        "bar",
        "diamond",
        "diamond-open",
        "none",
    ] {
        let l = run(&format!("    ends:\n      to: {m}\n"), &Limits::default());
        assert!(l.diagnostics.is_empty(), "{m}: {:#?}", l.diagnostics);
    }
}

#[test]
fn enums_are_checked_with_hints() {
    let l = run(
        "    route:
      style: wiggly
      exit: up
      enter: lef
    ends:
      from: arow
      to: crowfoot-one
    jumps: sometimes
",
        &Limits::default(),
    );
    let bad: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "schema.bad_enum")
        .collect();
    assert_eq!(bad.len(), 6, "{:#?}", l.diagnostics);
    assert!(
        bad.iter()
            .any(|d| d.hint.as_deref() == Some("Did you mean 'left'?"))
    );
    assert!(
        bad.iter()
            .any(|d| d.hint.as_deref() == Some("Did you mean 'arrow'?"))
    );
    let card = bad
        .iter()
        .find(|d| d.message.contains("crowfoot-one"))
        .unwrap();
    assert!(
        card.hint.as_ref().unwrap().contains("cardinality"),
        "{card:?}"
    );
}

#[test]
fn segment_indices_are_validated() {
    let l = run(
        "    route:
      style: straight
      segments:
        0: \"10%\"
",
        &Limits::default(),
    );
    assert!(
        codes(&l).contains(&"route.bad_segment".to_string()),
        "{:#?}",
        l.diagnostics
    );
    let l = run(
        "    route:
      segments:
        7: \"10%\"
        x: \"10%\"
        2: \"10%\"
",
        &Limits::default(),
    );
    assert_eq!(
        codes(&l)
            .iter()
            .filter(|c| *c == "route.bad_segment")
            .count(),
        2,
        "{:#?}",
        l.diagnostics
    );
    let l = run(
        "    route:
      via:
        - [1, 1]
      segments:
        5: \"10%\"
",
        &Limits::default(),
    );
    assert!(
        l.diagnostics.is_empty(),
        "6 segments allowed with one waypoint: {:#?}",
        l.diagnostics
    );
}

#[test]
fn the_waypoint_limit_is_enforced() {
    let limits = Limits {
        waypoints: 2,
        ..Limits::default()
    };
    let l = run(
        "    route:\n      via:\n        - [1, 1]\n        - [2, 2]\n        - [3, 3]\n",
        &limits,
    );
    assert!(
        codes(&l).contains(&"limit.waypoints".to_string()),
        "{:#?}",
        l.diagnostics
    );
}

#[test]
fn value_references_inside_routes_are_checked() {
    let l = run(
        "    route:
      via:
        - [\"nope.right\", 0]
        - [\"a.heder.left\", \"$space.zzz\"]
",
        &Limits::default(),
    );
    let c = codes(&l);
    assert!(c.contains(&"ref.unknown_element".to_string()), "{c:?}");
    assert!(c.contains(&"ref.unknown_token".to_string()), "{c:?}");
    assert!(c.contains(&"ref.unknown_slot".to_string()), "{c:?}");
}

#[test]
fn start_and_end_are_connector_ends_only_inside_connectors() {
    let l = run(
        "    route:\n      via:\n        - [\"start + 5\", 0]\n",
        &Limits::default(),
    );
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
    let doc =
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    at: [\"start + 5\", 0]\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    // Outside connectors `start` is an ordinary id, so this is a reference to a missing element.
    assert!(
        codes(&l).contains(&"ref.unknown_element".to_string()),
        "{:#?}",
        l.diagnostics
    );
}

#[test]
fn a_leg_has_up_to_five_addressable_segments() {
    let ok = run(
        "    route:
      segments:
        4: \"10%\"
",
        &Limits::default(),
    );
    assert!(
        !codes(&ok).contains(&"route.bad_segment".to_string()),
        "{:#?}",
        ok.diagnostics
    );
    let bad = run(
        "    route:
      segments:
        5: \"10%\"
",
        &Limits::default(),
    );
    let d = bad
        .diagnostics
        .iter()
        .find(|d| d.code == "route.bad_segment")
        .expect("bad segment");
    assert!(d.message.contains("at most 5 segments"), "{d:?}");
    assert!(d.hint.as_deref().unwrap().contains("0 to 4"), "{d:?}");
}
