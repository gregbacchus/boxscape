//! Feature 009: numbered markers and the legend.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, ResolvedGeometry};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

const BOXES: &str = "elements:
  api:
    type: box
    text: API
  db:
    type: box
    text: Database
";

fn run(body: &str) -> (Option<ResolvedGeometry>, Vec<String>) {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{body}");
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let r = resolve(&loaded, &Limits::default());
    // Warnings from validation are reported by `load`; a failed resolution repeats them.
    let mut codes: Vec<String> = r.diagnostics.iter().map(|d| d.code.to_string()).collect();
    if r.geometry.is_some() {
        codes.extend(loaded.diagnostics.iter().map(|d| d.code.to_string()));
    }
    (r.geometry, codes)
}

fn solve(body: &str) -> ResolvedGeometry {
    let (g, codes) = run(body);
    assert!(codes.is_empty(), "{codes:?}");
    g.unwrap()
}

fn r(r: Rect) -> [i64; 4] {
    [r.x, r.y, r.w, r.h].map(boxscape_core::value::Num::thousandths)
}

const NOTES: &str = "callouts:
  second:
    text: Primary only
    target: db
    marker: \"2\"
  first:
    text: Signed requests
    target: api
    marker: \"1\"
";

#[test]
fn a_marker_sits_on_the_top_right_corner_of_its_element() {
    let g = solve(&format!(
        "{BOXES}markers:\n  spot:\n    label: \"1\"\n    target: api\ncallouts:\n  n:\n    text: x\n    marker: \"1\"\nlegend:\n  title: Notes\n"
    ));
    let (m, api) = (r(g.markers["spot"].r#box), r(g.elements["api"].abs));
    assert_eq!(m[2], 18_000);
    assert_eq!(
        [m[0] + m[2] / 2, m[1] + m[3] / 2],
        [api[0] + api[2], api[1]]
    );
    // The note carries no target, so only the legend shows it.
    assert!(g.callouts.is_empty());
}

#[test]
fn with_a_legend_notes_are_listed_in_order_below_the_diagram_and_not_drawn_twice() {
    let without = solve(BOXES);
    let g = solve(&format!("{BOXES}{NOTES}legend:\n  title: Notes\n"));
    assert!(g.callouts.is_empty());
    assert_eq!(g.markers.len(), 2);
    let legend = g.legend.unwrap();
    let labels: Vec<_> = legend
        .entries
        .iter()
        .map(|e| e.marker.label.lines[0].text.as_str())
        .collect();
    assert_eq!(labels, ["1", "2"]);
    let api = r(without.elements["api"].abs);
    assert!(r(legend.r#box)[1] >= api[1] + api[3]);
    assert_eq!(without.elements, g.elements);
}

#[test]
fn without_a_legend_the_note_is_drawn_and_numbered() {
    let g = solve(&format!("{BOXES}{NOTES}"));
    assert!(g.legend.is_none());
    assert_eq!(g.callouts["first"].text.lines[0].text, "1. Signed requests");
    assert_eq!(g.markers.len(), 2);
    assert!(
        g.callouts["first"]
            .leader
            .as_ref()
            .unwrap()
            .marker
            .is_none()
    );
}

#[test]
fn duplicate_and_unmatched_numbers_are_warnings() {
    let (_, codes) = run(&format!(
        "{BOXES}{}legend:\n  title: N\n",
        NOTES.replace("\"2\"", "\"1\"")
    ));
    assert_eq!(codes, ["marker.duplicate"]);
    let (_, codes) = run(&format!(
        "{BOXES}markers:\n  m:\n    label: \"7\"\n    target: api\n"
    ));
    assert_eq!(codes, ["marker.unmatched"]);
    let (_, codes) = run(&format!(
        "{BOXES}callouts:\n  n:\n    text: x\n    marker: \"1\"\nlegend:\n  title: N\n"
    ));
    assert_eq!(codes, ["marker.unmatched"]);
}

#[test]
fn a_note_with_nowhere_to_go_is_an_error() {
    let (_, codes) = run(&format!(
        "{BOXES}callouts:\n  n:\n    text: x\n    marker: \"1\"\n"
    ));
    assert_eq!(codes, ["schema.missing_property"]);
}

#[test]
fn canonical_form_round_trips() {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\n\n{BOXES}\ncallouts:\n  n:\n    text: Over TLS\n    marker: \"1\"\n\nmarkers:\n  m:\n    label: \"1\"\n    target: api\n\nlegend:\n  title: Notes\n  at: [0, 200]\n"
    );
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert_eq!(canon::canonicalize(&loaded).unwrap(), doc);
}
