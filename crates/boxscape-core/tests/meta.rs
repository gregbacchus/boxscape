//! Metadata validation: `meta.no_title`, `meta.bad_source` (FR-033).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::diag::Severity;
use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(head: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\n{head}elements:\n  a:\n    type: box\n");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn has(l: &Loaded, code: &str) -> Option<Severity> {
    l.diagnostics
        .iter()
        .find(|d| d.code == code)
        .map(|d| d.severity)
}

#[test]
fn a_missing_title_is_only_a_warning() {
    let l = run("");
    assert_eq!(has(&l, "meta.no_title"), Some(Severity::Warning));
    assert!(l.is_valid());
}

#[test]
fn a_blank_title_counts_as_missing() {
    assert!(has(&run("title: \"  \"\n"), "meta.no_title").is_some());
}

#[test]
fn a_title_silences_the_warning() {
    assert!(has(&run("title: T\n"), "meta.no_title").is_none());
}

#[test]
fn good_sources_pass() {
    for s in [
        "https://example.com",
        "http://example.com/a/b?q=1#x",
        "https://example.com:8080/x",
    ] {
        let l = run(&format!("title: T\nsource: \"{s}\"\n"));
        assert!(has(&l, "meta.bad_source").is_none(), "{s}");
    }
}

#[test]
fn bad_sources_are_errors() {
    for s in [
        "ftp://example.com",
        "example.com",
        "/local/path",
        "javascript:alert(1)",
        "https://user:pw@example.com",
        "https://",
        "https://exa mple.com",
        "file:///etc/passwd",
    ] {
        let l = run(&format!("title: T\nsource: \"{s}\"\n"));
        assert_eq!(has(&l, "meta.bad_source"), Some(Severity::Error), "{s}");
        assert!(!l.is_valid());
    }
}

#[test]
fn the_bad_source_diagnostic_points_at_the_value() {
    let l = run("title: T\nsource: \"nope\"\n");
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "meta.bad_source")
        .unwrap();
    assert_eq!(d.location.as_ref().unwrap().line, Some(3));
    assert!(d.hint.is_some());
}
