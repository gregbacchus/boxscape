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
use boxscape_core::model::Scalar;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_style;
use boxscape_core::{Loaded, load};

const BODY: &str = "title: Switch\nelements:\n  api:\n    type: box\n    class:\n      - service\n    text: API\n  note:\n    type: text\n    text: hello\nconnectors:\n  c:\n    from: api\n    to: note\n";

const ALT: &str = "theme: alt\nversion: 1\ntokens:\n  colour.fill.grey: \"#112233\"\n  colour.ink.grey: \"#ffffff\"\n  colour.text: \"#eeeeee\"\n";

fn run(themes: &[&str]) -> Loaded {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let doc = format!("boxscape: \"0.1\"\n{head}{BODY}");
    let r = InMemoryResolver::new().with_theme("./alt.theme.yaml", ALT);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

#[test]
fn switching_theme_changes_styles_but_not_elements() {
    let (base, alt) = (run(&[]), run(&["./alt.theme.yaml"]));
    assert_eq!(
        base.diagram.as_ref().unwrap().elements,
        alt.diagram.as_ref().unwrap().elements
    );
    assert_eq!(
        base.diagram.as_ref().unwrap().connectors,
        alt.diagram.as_ref().unwrap().connectors
    );
    let api = Id::parse("api").unwrap();
    let (a, b) = (effective_style(&base, &api), effective_style(&alt, &api));
    assert_ne!(a, b);
    assert_eq!(a.0.get("fill"), Some(&Scalar::Text("#f1f5f9".into())));
    assert_eq!(b.0.get("fill"), Some(&Scalar::Text("#112233".into())));
    let note = Id::parse("note").unwrap();
    assert_ne!(
        effective_style(&base, &note).0.get("text.colour"),
        effective_style(&alt, &note).0.get("text.colour")
    );
    let conn = Id::parse("c").unwrap();
    assert!(effective_style(&base, &conn).0.contains_key("stroke"));
}

#[test]
fn inline_style_wins_over_any_theme() {
    let doc = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/default@1\nelements:\n  api:\n    type: box\n    style:\n      fill: \"#123456\"\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let s = effective_style(&l, &Id::parse("api").unwrap());
    assert_eq!(s.0.get("fill"), Some(&Scalar::Text("#123456".into())));
}

#[test]
fn every_builtin_theme_loads_cleanly() {
    for (name, _) in boxscape_core::theme::BUILTIN {
        let l = run(&[name]);
        let other: Vec<_> = l
            .diagnostics
            .iter()
            .filter(|d| d.code != "ref.unknown_class")
            .collect();
        assert!(other.is_empty(), "{name}: {other:?}");
    }
}
