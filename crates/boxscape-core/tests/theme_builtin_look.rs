//! The default theme's look (feature 003, US1, contracts/builtin-themes.md rules 5 and 6).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::{Id, Scalar};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::effective_style;
use boxscape_core::value::Num;
use boxscape_core::{Loaded, load};

fn run(theme: &str) -> Loaded {
    let doc = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/themes/default-look.boxscape.yaml"),
    )
    .unwrap()
    .replacen("elements:", &format!("{theme}elements:"), 1);
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

fn n(v: i64) -> Scalar {
    Scalar::Number(Num::from_thousandths(v * 1000))
}

fn t(s: &str) -> Scalar {
    Scalar::Text(s.to_string())
}

fn get(l: &Loaded, id: &str, prop: &str) -> Option<Scalar> {
    let id = Id::parse(id).unwrap();
    boxscape_core::theme::effective_connector_style(l, &id)
        .unwrap_or_else(|| effective_style(l, &id))
        .0
        .get(prop)
        .cloned()
}

#[test]
fn unstyled_box_is_pastel_rounded_and_has_no_outline() {
    let l = run("");
    assert_eq!(get(&l, "b", "fill"), Some(t("#f1f5f9")));
    assert_eq!(get(&l, "b", "stroke"), Some(t("none")));
    assert_eq!(get(&l, "b", "radius"), Some(n(12)));
    assert_eq!(get(&l, "b", "text.colour"), Some(t("#1f2937")));
}

#[test]
fn container_has_a_subtle_outline_and_is_roomy() {
    let l = run("");
    assert_eq!(get(&l, "g", "stroke"), Some(t("#e2e8f0")));
    assert_eq!(get(&l, "g", "stroke.width"), Some(n(1)));
    assert_eq!(get(&l, "g", "radius"), Some(n(18)));
    assert_eq!(get(&l, "g", "gap"), Some(n(24)));
}

#[test]
fn connectors_are_rounded() {
    let l = run("");
    assert_eq!(get(&l, "c", "route.radius"), Some(n(10)));
    assert_eq!(get(&l, "c", "stroke"), Some(t("#94a3b8")));
}

#[test]
fn naming_the_default_changes_nothing() {
    let none = run("");
    let named = run("theme:\n  - boxscape/default@1\n");
    for id in ["b", "g", "c"] {
        assert_eq!(
            effective_style(&none, &Id::parse(id).unwrap()),
            effective_style(&named, &Id::parse(id).unwrap())
        );
    }
}
