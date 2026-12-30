//! Feature 008: cardinality as crow's-foot markers or UML multiplicity labels.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::geom::resolve;
use boxscape_core::geom::result::ResolvedGeometry;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

fn solve(extra: &str, cardinality: &str) -> ResolvedGeometry {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\n{extra}elements:
  a:
    type: entity
    columns:
      id: int
  b:
    type: entity
    columns:
      a_id: int
connectors:
  c:
    from: a.rows.id
    to: b.rows.a_id
    cardinality:
{cardinality}"
    );
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let r = resolve(&loaded, &Limits::default());
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    r.geometry.unwrap()
}

const BOTH: &str = "      from: exactly-one\n      to: zero-or-many\n";

fn markers(g: &ResolvedGeometry) -> Vec<String> {
    let m = serde_json::to_value(&g.connectors["c"].markers).unwrap();
    ["start", "end"]
        .iter()
        .filter_map(|k| m.get(k)?.get("marker")?.as_str().map(String::from))
        .collect()
}

fn labels(g: &ResolvedGeometry) -> Vec<String> {
    g.connectors["c"]
        .labels
        .iter()
        .map(|l| l.text.clone())
        .collect()
}

#[test]
fn crowfoot_is_the_default() {
    let g = solve("", BOTH);
    assert_eq!(markers(&g), ["exactly-one", "zero-or-many"]);
    assert!(labels(&g).is_empty());
}

#[test]
fn uml_draws_multiplicity_beside_each_end_and_no_markers() {
    for (extra, card) in [
        ("", format!("{BOTH}      notation: uml\n")),
        (
            "styles:\n  - select: connector\n    set:\n      cardinality.notation: uml\n",
            BOTH.to_string(),
        ),
    ] {
        let g = solve(extra, &card);
        assert!(markers(&g).is_empty());
        assert_eq!(labels(&g), ["1", "0..*"]);
        let c = &g.connectors["c"];
        let (from, to) = (c.start.point, c.end.point);
        let (l0, l1) = (c.labels[0].r#box, c.labels[1].r#box);
        // Each label sits outside its entity, just above the line.
        assert!(l0.x >= from.x && l0.y.thousandths() + l0.h.thousandths() <= from.y.thousandths());
        assert!(l1.x.thousandths() + l1.w.thousandths() <= to.x.thousandths());
    }
}

#[test]
fn a_connector_notation_overrides_the_style() {
    let g = solve(
        "styles:\n  - select: connector\n    set:\n      cardinality.notation: uml\n",
        &format!("{BOTH}      notation: crowfoot\n"),
    );
    assert_eq!(markers(&g).len(), 2);
}
