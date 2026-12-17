//! Theme stacking: the default theme is always the first layer (feature 003, FR-002, FR-006).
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

const BODY: &str = "title: Stack\nelements:\n  b:\n    type: box\n    text: A\n";

fn run(themes: &[&str]) -> Loaded {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let doc = format!("boxscape: \"0.1\"\n{head}{BODY}");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

fn style(l: &Loaded) -> boxscape_core::model::Style {
    effective_style(l, &Id::parse("b").unwrap())
}

#[test]
fn no_theme_equals_the_default_alone() {
    assert_eq!(style(&run(&[])), style(&run(&["boxscape/default@1"])));
    assert_eq!(
        run(&[]).themes.tokens,
        run(&["boxscape/default@1"]).themes.tokens
    );
}

#[test]
fn the_default_is_always_first_and_listed_once() {
    let l = run(&["boxscape/default@1"]);
    let refs: Vec<_> = l
        .themes
        .themes
        .iter()
        .map(|t| t.reference.as_str())
        .collect();
    assert_eq!(refs, ["boxscape/default@1"]);
}
