//! Override themes are token-only and aspect-pure (feature 003, contracts/builtin-themes.md rules 3 and 4).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::theme::BUILTIN;
use std::collections::BTreeSet;

fn doc(name: &str) -> boxscape_core::model::theme::ThemeDoc {
    let text = BUILTIN
        .iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("{name} is not built in"))
        .1;
    let l = boxscape_core::load(
        format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - {name}\n").as_bytes(),
        &boxscape_core::limits::Limits::default(),
        &boxscape_core::resolver::InMemoryResolver::new(),
    );
    assert!(l.is_valid(), "{:?} {text}", l.diagnostics);
    l.themes
        .themes
        .iter()
        .find(|t| t.reference == name)
        .unwrap()
        .doc
        .clone()
}

fn pure(name: &str, allowed: &[&str], forbidden: &[&str]) {
    let d = doc(name);
    assert!(
        d.rules.is_empty() && d.containers.is_empty() && d.extends.is_empty(),
        "{name}"
    );
    assert!(!d.tokens.is_empty());
    for k in d.tokens.keys() {
        let ns = k.split('.').next().unwrap();
        assert!(allowed.contains(&ns), "{name} touches {k}");
        assert!(!forbidden.contains(&k.as_str()), "{name} touches {k}");
    }
}

#[test]
fn compact_touches_only_spacing_type_and_size_tokens() {
    pure(
        "boxscape/compact@1",
        &[
            "space", "radius", "stroke", "font", "marker", "jump", "size",
        ],
        &["font.base"],
    );
}

#[test]
fn vivid_and_night_touch_only_color_tokens() {
    pure("boxscape/vivid@1", &["color"], &[]);
    pure("boxscape/night@1", &["color"], &[]);
}

#[test]
fn color_overrides_define_the_same_names_as_default() {
    let base: BTreeSet<_> = doc("boxscape/default@1")
        .tokens
        .keys()
        .filter(|k| k.starts_with("color."))
        .cloned()
        .collect();
    for n in ["boxscape/vivid@1", "boxscape/night@1"] {
        let got: BTreeSet<_> = doc(n).tokens.keys().cloned().collect();
        assert_eq!(got, base, "{n}");
    }
}
