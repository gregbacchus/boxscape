//! Retired built-in themes give a dedicated error (feature 003, FR-013).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

fn diags(theme: &str) -> Vec<(String, Option<String>)> {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - {theme}\n  - boxscape/nope@1\n");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    l.diagnostics
        .iter()
        .map(|d| (d.code.clone(), d.hint.clone()))
        .collect()
}

#[test]
fn each_retired_theme_names_its_replacement_and_is_reported_with_other_errors() {
    for (name, expect) in [
        ("boxscape/light@1", "boxscape/default@2"),
        ("boxscape/mono@1", "boxscape/default@2"),
        ("boxscape/dark@1", "boxscape/night@1"),
    ] {
        let d = diags(name);
        let retired = d
            .iter()
            .find(|(c, _)| c == "ref.retired_theme")
            .unwrap_or_else(|| panic!("{name}: {d:?}"));
        assert!(
            retired.1.as_deref().unwrap_or("").contains(expect),
            "{name}: {retired:?}"
        );
        assert!(d.iter().any(|(c, _)| c == "ref.unknown_theme"), "{d:?}");
    }
}
