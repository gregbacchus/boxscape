//! Hue classes follow the theme stack (feature 003, quickstart step 3).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::model::{Id, Scalar};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_style;

fn fill(themes: &[&str]) -> String {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\n{head}elements:\n  b:\n    type: box\n    class:\n      - blue\n    text: A\n"
    );
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    match effective_style(&l, &Id::parse("b").unwrap()).0.get("fill") {
        Some(Scalar::Text(t)) => t.clone(),
        o => panic!("{o:?}"),
    }
}

#[test]
fn a_hue_class_recolours_with_the_stack() {
    assert_eq!(fill(&[]), "#dbeafe");
    assert_eq!(fill(&["boxscape/vivid@1"]), "#2563eb");
    assert_eq!(fill(&["boxscape/night@1"]), "#1e3a5f");
}
