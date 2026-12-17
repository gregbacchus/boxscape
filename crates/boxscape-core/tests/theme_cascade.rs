//! The cascade (FR-019, FR-020b): layer order, specificity, source order, per-property merge.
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
use boxscape_core::{Loaded, load};

const THEME: &str = "theme: acme
version: 1
rules:
  - select: box
    set:
      fill: \"#111111\"
      stroke: \"#222222\"
      opacity: 0.5
  - select: .hot
    set:
      fill: \"#aa0000\"
";

fn run(doc: &str) -> Loaded {
    let r = InMemoryResolver::new().with_theme("./acme.theme.yaml", THEME);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

fn prop(l: &Loaded, id: &str, name: &str) -> Option<Scalar> {
    effective_style(l, &Id::parse(id).unwrap())
        .0
        .get(name)
        .cloned()
}

fn text(s: &str) -> Option<Scalar> {
    Some(Scalar::Text(s.into()))
}

fn doc(extra: &str, el_extra: &str) -> String {
    format!(
        "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./acme.theme.yaml\n{extra}elements:\n  a:\n    type: box\n    class:\n      - hot\n{el_extra}"
    )
}

#[test]
fn theme_applies_and_specificity_wins_inside_a_layer() {
    let l = run(&doc("", ""));
    // .hot (class) beats box (type) for fill; box still supplies the other properties (per-property merge).
    assert_eq!(prop(&l, "a", "fill"), text("#aa0000"));
    assert_eq!(prop(&l, "a", "stroke"), text("#222222"));
    assert!(prop(&l, "a", "opacity").is_some());
}

#[test]
fn diagram_styles_beat_the_theme_even_with_lower_specificity() {
    let l = run(&doc(
        "styles:\n  - select: box\n    set:\n      fill: \"#00ff00\"\n",
        "",
    ));
    assert_eq!(
        prop(&l, "a", "fill"),
        text("#00ff00"),
        "L2 box beats L1 .hot"
    );
    assert_eq!(prop(&l, "a", "stroke"), text("#222222"));
}

#[test]
fn inline_style_beats_everything() {
    let l = run(&doc(
        "styles:\n  - select: .hot\n    set:\n      fill: \"#00ff00\"\n",
        "    style:\n      fill: \"#0000ff\"\n",
    ));
    assert_eq!(prop(&l, "a", "fill"), text("#0000ff"));
}

#[test]
fn source_order_breaks_ties_within_a_layer() {
    let l = run(&doc(
        "styles:\n  - select: .hot\n    set:\n      fill: \"#010101\"\n  - select: .hot\n    set:\n      fill: \"#020202\"\n",
        "",
    ));
    assert_eq!(prop(&l, "a", "fill"), text("#020202"));
}

#[test]
fn specificity_beats_source_order_within_a_layer() {
    let l = run(&doc(
        "styles:\n  - select: box.hot\n    set:\n      fill: \"#010101\"\n  - select: box\n    set:\n      fill: \"#020202\"\n",
        "",
    ));
    assert_eq!(prop(&l, "a", "fill"), text("#010101"));
}

#[test]
fn tokens_resolve_after_layering() {
    let d = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/light@1\ntokens:\n  colour.surface: \"#abcdef\"\nelements:\n  a:\n    type: box\n";
    let l = run(d);
    // The built-in rule says fill: $colour.surface; the diagram redefines the token, so the rule picks it up.
    assert_eq!(prop(&l, "a", "fill"), text("#abcdef"));
}

#[test]
fn no_theme_means_no_style() {
    let l = run("boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n");
    assert!(effective_style(&l, &Id::parse("a").unwrap()).0.is_empty());
}
