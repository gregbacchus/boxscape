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
    assert_eq!(get(&l, "b", "fill"), Some(t("#dbeafe")));
    assert_eq!(get(&l, "b", "stroke"), Some(t("none")));
    assert_eq!(get(&l, "b", "radius"), Some(n(14)));
    assert_eq!(get(&l, "b", "text.color"), Some(t("#1f2937")));
}

#[test]
fn container_has_a_subtle_outline_and_is_roomy() {
    let l = run("");
    assert_eq!(get(&l, "g", "stroke"), Some(t("#e2e8f0")));
    assert_eq!(get(&l, "g", "stroke.width"), Some(n(1)));
    assert_eq!(get(&l, "g", "radius"), Some(n(20)));
    assert_eq!(get(&l, "g", "gap"), Some(n(28)));
}

#[test]
fn connectors_are_rounded_and_visible_on_tinted_panels() {
    let l = run("");
    assert_eq!(get(&l, "c", "route.radius"), Some(n(10)));
    assert_eq!(get(&l, "c", "stroke"), Some(t("#566681")));
}

#[test]
fn default_blue_and_indigo_use_distinct_fills() {
    let diagram = include_bytes!("../../../examples/themes/palette-classes.boxscape.yaml");
    let loaded = load(diagram, &Limits::default(), &InMemoryResolver::new());
    assert!(loaded.is_valid(), "{:?}", loaded.diagnostics);
    assert_eq!(get(&loaded, "web", "fill"), Some(t("#dbeafe")));
    assert_eq!(get(&loaded, "api", "fill"), Some(t("#d3cbe7")));
}

#[test]
fn panel_subtitle_sits_nearer_the_title() {
    let diagram = include_str!("../../../examples/containers/nested-cards.boxscape.yaml");
    for (theme, content_gap) in [("default", 16_000), ("compact", 8_000)] {
        let themed = diagram.replace("boxscape/default@1", &format!("boxscape/{theme}@1"));
        let limits = Limits::default();
        let loaded = load(themed.as_bytes(), &limits, &InMemoryResolver::new());
        let result = boxscape_core::geom::resolve(&loaded, &limits);
        let geometry = result.geometry.expect("nested cards resolve");
        let panel = &geometry.elements["done"];
        let title = panel.slots["title"].text.as_ref().unwrap();
        let subtitle = panel.slots["subtitle"].text.as_ref().unwrap();
        let child = &geometry.elements["t3"];

        assert_eq!(
            subtitle.at.y.thousandths() - title.at.y.thousandths() - title.height.thousandths(),
            0,
            "{theme} title-to-subtitle gap"
        );
        assert_eq!(
            child.abs.y.thousandths() - subtitle.at.y.thousandths() - subtitle.height.thousandths(),
            content_gap,
            "{theme} subtitle-to-content gap"
        );
    }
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

#[test]
fn mockup_metrics_and_reference_font() {
    let d = run("");
    assert_eq!(get(&d, "b", "font.family"), Some(t("Inter")));
    assert_eq!(get(&d, "g", "padding"), Some(n(28)));
    assert_eq!(
        get(&d, "c", "stroke.width"),
        Some(Scalar::Number(Num::from_thousandths(1600)))
    );
    let compact = run("theme:\n  - boxscape/compact@1\n");
    assert_eq!(get(&compact, "g", "gap"), Some(n(14)));
    assert_eq!(
        get(&compact, "b", "font.size"),
        Some(Scalar::Number(Num::from_thousandths(12500)))
    );
}
