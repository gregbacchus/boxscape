//! The resolution entry point (contracts/resolved-geometry.md).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

fn loaded(doc: &str) -> boxscape_core::Loaded {
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

#[test]
fn an_empty_diagram_resolves_to_the_default_canvas() {
    let l = loaded("boxscape: \"0.1\"\ntitle: T\n");
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let r = resolve(&l, &Limits::default());
    let g = r.geometry.expect("geometry");
    assert!(g.elements.is_empty() && g.connectors.is_empty());
    let j = serde_json::to_string(&g.canvas).unwrap();
    assert_eq!(j, r#"{"x":0,"y":0,"w":32,"h":32}"#);
    assert!(r.diagnostics.is_empty());
}

#[test]
fn a_document_that_failed_validation_returns_its_errors_and_no_geometry() {
    let l = loaded("boxscape: \"0.1\"\ntitle: T\nelemets: {}\n");
    assert!(!l.is_valid());
    let r = resolve(&l, &Limits::default());
    assert!(r.geometry.is_none());
    assert!(
        r.diagnostics
            .iter()
            .any(|d| d.code == "schema.unknown_property")
    );
}

#[test]
fn the_work_budget_is_spent_and_exceeded_deterministically() {
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    text: A\n";
    let l = loaded(doc);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let tight = Limits {
        work: 0,
        ..Limits::default()
    };
    let r1 = resolve(&l, &tight);
    let r2 = resolve(&l, &tight);
    assert!(r1.geometry.is_none());
    assert_eq!(
        r1.diagnostics
            .iter()
            .filter(|d| d.code == "limit.work")
            .count(),
        1
    );
    assert_eq!(r1, r2);
    assert!(resolve(&l, &Limits::default()).is_ok());
}
