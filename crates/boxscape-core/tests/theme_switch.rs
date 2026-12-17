//! SC-004: changing only the `theme` reference restyles everything with zero element edits.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::Id;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_style;
use boxscape_core::{Loaded, load};

const BODY: &str = "title: Switch\nelements:\n  api:\n    type: box\n    class:\n      - service\n    text: API\n  note:\n    type: text\n    text: hello\nconnectors:\n  c:\n    from: api\n    to: note\n";

fn run(theme: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntheme:\n  - {theme}\n{BODY}");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

#[test]
fn switching_theme_changes_styles_but_not_elements() {
    let (light, dark, mono) = (
        run("boxscape/light@1"),
        run("boxscape/dark@1"),
        run("boxscape/mono@1"),
    );
    assert_eq!(
        light.diagram.as_ref().unwrap().elements,
        dark.diagram.as_ref().unwrap().elements
    );
    assert_eq!(
        light.diagram.as_ref().unwrap().connectors,
        mono.diagram.as_ref().unwrap().connectors
    );
    let api = Id::parse("api").unwrap();
    let (a, b, c) = (
        effective_style(&light, &api),
        effective_style(&dark, &api),
        effective_style(&mono, &api),
    );
    assert_ne!(a, b);
    assert_ne!(a.0.get("fill"), b.0.get("fill"));
    assert_ne!(a.0.get("fill"), c.0.get("fill"));
    let note = Id::parse("note").unwrap();
    assert_ne!(
        effective_style(&light, &note).0.get("text.colour"),
        effective_style(&dark, &note).0.get("text.colour")
    );
    let conn = Id::parse("c").unwrap();
    assert!(effective_style(&light, &conn).0.contains_key("stroke"));
}

#[test]
fn inline_style_wins_over_any_theme() {
    let doc = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/dark@1\nelements:\n  api:\n    type: box\n    style:\n      fill: \"#123456\"\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let s = effective_style(&l, &Id::parse("api").unwrap());
    assert_eq!(
        s.0.get("fill"),
        Some(&boxscape_core::model::Scalar::Text("#123456".into()))
    );
}

#[test]
fn every_builtin_theme_loads_cleanly() {
    for name in ["boxscape/light@1", "boxscape/dark@1", "boxscape/mono@1"] {
        let l = run(name);
        let other: Vec<_> = l
            .diagnostics
            .iter()
            .filter(|d| d.code != "ref.unknown_class")
            .collect();
        assert!(other.is_empty(), "{name}: {other:?}");
    }
}
