//! Format versioning: missing, unsupported, newer-minor and same-minor behaviour (FR-001, FR-034).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(doc: &str) -> Loaded {
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<&str> {
    l.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

#[test]
fn a_missing_version_stops_interpretation() {
    let l = run("title: T\nelements:\n  a:\n    type: box\n");
    assert_eq!(codes(&l), ["version.missing"]);
    assert!(l.diagram.is_none());
}

#[test]
fn an_empty_document_is_a_missing_version() {
    assert_eq!(codes(&run("")), ["version.missing"]);
}

#[test]
fn a_newer_major_is_unsupported_and_nothing_else_is_interpreted() {
    let l = run("boxscape: \"2.0\"\ntitle: T\nbogus: 1\nelements:\n  a:\n    type: nonsense\n");
    assert_eq!(codes(&l), ["version.unsupported"]);
    assert!(l.diagram.is_none());
}

#[test]
fn malformed_versions_are_unsupported() {
    for v in [
        "\"x\"",
        "\"1\"",
        "\"0.1.2\"",
        "\"0.\"",
        "\"-1.0\"",
        "\"0.99999\"",
    ] {
        let l = run(&format!("boxscape: {v}\n"));
        assert_eq!(codes(&l), ["version.unsupported"], "{v}");
    }
}

#[test]
fn a_newer_minor_downgrades_unknown_properties_to_warnings() {
    let l = run("boxscape: \"0.99\"\ntitle: T\nfuture: 1\nelements:\n  a:\n    type: box\n");
    assert_eq!(codes(&l), ["version.unknown_property"]);
    assert!(l.is_valid());
}

#[test]
fn the_same_minor_rejects_unknown_properties() {
    let l = run("boxscape: \"0.1\"\ntitle: T\nfuture: 1\nelements:\n  a:\n    type: box\n");
    assert_eq!(codes(&l), ["schema.unknown_property"]);
    assert!(!l.is_valid());
}
