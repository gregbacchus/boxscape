//! Built-in themes at one version each, the `size` token namespace and the default box size and color
//! (feature 005, FR-009 to FR-018; contracts/default-size.md).
//! Geometry numbers are derived by hand: a mono glyph is 6 wide at size 10, a text line is 12.5 high.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::geom::resolve;
use boxscape_core::geom::result::ResolvedGeometry;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::theme::catalog::{TokenKind, TokenListing};
use boxscape_core::theme::{BASE, BUILTIN};

/// Mono text and no padding: only the size tokens decide the box size.
const MONO: &str = "theme: m
version: 1
rules:
  - select: box
    set:
      padding: 0
      radius: 0
      font.family: mono
      font.size: 10
  - select: text
    set:
      font.family: mono
      font.size: 10
  - select: container
    set:
      padding: 0
      gap: 0
";

fn load_with(themes: &[&str], tokens: &str, body: &str) -> boxscape_core::Loaded {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n{list}{tokens}{body}");
    let r = InMemoryResolver::new().with_theme("./m.theme.yaml", MONO);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:#?}\n{doc}", l.diagnostics);
    l
}

fn geo_with(themes: &[&str], tokens: &str, body: &str) -> ResolvedGeometry {
    let l = load_with(themes, tokens, body);
    let r = resolve(&l, &Limits::default());
    r.geometry
        .unwrap_or_else(|| panic!("no geometry: {:#?}", r.diagnostics))
}

fn geo(body: &str) -> ResolvedGeometry {
    geo_with(&["./m.theme.yaml"], "", body)
}

fn size(g: &ResolvedGeometry, id: &str) -> (i64, i64) {
    let b = &g.elements[id].r#box;
    (b.w.thousandths(), b.h.thousandths())
}

#[test]
fn each_builtin_has_one_version_and_the_base_is_default_one() {
    assert_eq!(BASE, "boxscape/default@1");
    let names: Vec<&str> = BUILTIN.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names,
        [
            "boxscape/default@1",
            "boxscape/compact@1",
            "boxscape/vivid@1",
            "boxscape/night@1"
        ]
    );
}

#[test]
fn size_tokens_are_listed_with_kind_size_and_a_purpose() {
    let l = load_with(&[], "", "elements:\n  a:\n    type: box\n");
    let listing = TokenListing::of(&l);
    for (name, value) in [("size.box.width", "160"), ("size.box.height", "fit")] {
        let t = listing
            .tokens
            .iter()
            .find(|t| t.name == name)
            .unwrap_or_else(|| panic!("{name} missing"));
        assert_eq!(t.kind, TokenKind::Size, "{name}");
        assert!(t.purpose.is_some(), "{name} has no purpose");
        assert_eq!(
            serde_json::to_string(&t.value).unwrap().trim_matches('"'),
            value
        );
    }
}

#[test]
fn compact_sets_the_default_width_to_120() {
    let l = load_with(
        &["boxscape/compact@1"],
        "",
        "elements:\n  a:\n    type: box\n",
    );
    let listing = TokenListing::of(&l);
    let w = listing
        .tokens
        .iter()
        .find(|t| t.name == "size.box.width")
        .unwrap();
    assert_eq!(serde_json::to_string(&w.value).unwrap(), "120");
    let h = listing
        .tokens
        .iter()
        .find(|t| t.name == "size.box.height")
        .unwrap();
    assert_eq!(h.origin, "boxscape/default@1");
}

#[test]
fn a_size_token_takes_a_number_or_fit_only() {
    for ok in ["160", "0", "fit"] {
        let doc = format!("boxscape: \"0.1\"\ntitle: T\ntokens:\n  size.box.width: {ok}\n");
        let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        assert!(l.is_valid(), "{ok}: {:?}", l.diagnostics);
    }
    for bad in ["-1", "wide", "\"50%\"", "fill"] {
        let doc = format!("boxscape: \"0.1\"\ntitle: T\ntokens:\n  size.box.width: {bad}\n");
        let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        assert!(
            l.diagnostics.iter().any(|d| d.code == "schema.wrong_type"),
            "{bad}: {:?}",
            l.diagnostics
        );
    }
}

#[test]
fn an_unsized_box_is_160_wide_and_as_tall_as_its_text() {
    // Default tokens: width 160, height fit. "ab" = 12 wide, 12.5 high of text; no padding.
    let g = geo(
        "elements:\n  a:\n    type: box\n    text: ab\n  b:\n    type: box\n    text: a much longer label\n",
    );
    assert_eq!(size(&g, "a"), (160_000, 12_500));
    assert_eq!(size(&g, "b").0, 160_000);
}

#[test]
fn a_box_without_text_keeps_the_default_width() {
    let g = geo("elements:\n  a:\n    type: box\n");
    assert_eq!(size(&g, "a"), (160_000, 0));
}

#[test]
fn compact_boxes_are_120_wide() {
    let g = geo_with(
        &["boxscape/compact@1", "./m.theme.yaml"],
        "",
        "elements:\n  a:\n    type: box\n    text: ab\n",
    );
    assert_eq!(size(&g, "a"), (120_000, 12_500));
}

#[test]
fn an_explicit_size_wins_on_each_axis() {
    // fit on both axes: 2 glyphs = 12 x 12.5.
    let g = geo(
        "elements:\n  a:\n    type: box\n    text: ab\n    size: [fit, fit]\n  b:\n    type: box\n    text: ab\n    size: [200, auto]\n  c:\n    type: box\n    text: ab\n    size: [auto, 40]\n",
    );
    assert_eq!(size(&g, "a"), (12_000, 12_500));
    assert_eq!(size(&g, "b"), (200_000, 12_500));
    assert_eq!(size(&g, "c"), (12_000, 40_000));
}

#[test]
fn diagram_tokens_override_the_defaults() {
    let g = geo_with(
        &["./m.theme.yaml"],
        "tokens:\n  size.box.width: 90\n  size.box.height: 30\n",
        "elements:\n  a:\n    type: box\n    text: ab\n",
    );
    assert_eq!(size(&g, "a"), (90_000, 30_000));
}

#[test]
fn a_size_token_reference_follows_the_token_value() {
    let g = geo_with(
        &["./m.theme.yaml"],
        "tokens:\n  size.box.width: 70\n",
        "elements:\n  a:\n    type: box\n    text: ab\n    size: [$size.box.width, $size.box.height]\n",
    );
    // width 70 fixed; height token is `fit` -> 12.5.
    assert_eq!(size(&g, "a"), (70_000, 12_500));
}

#[test]
fn text_wraps_at_the_default_width_and_the_height_grows() {
    // Width 36 (6 glyphs of 6): "aaaa bbbb" wraps to two lines: 2 x 12.5 = 25.
    let g = geo_with(
        &["./m.theme.yaml"],
        "tokens:\n  size.box.width: 36\n",
        "elements:\n  a:\n    type: box\n    text: aaaa bbbb\n",
    );
    assert_eq!(size(&g, "a"), (36_000, 25_000));
}

#[test]
fn text_elements_and_containers_ignore_the_box_tokens() {
    let g = geo(
        "elements:\n  t:\n    type: text\n    text: ab\n  c:\n    type: container\n    children:\n      x:\n        type: box\n        text: ab\n",
    );
    assert_eq!(size(&g, "t"), (12_000, 12_500));
    // The container fits its only child (160 x 12.5).
    assert_eq!(size(&g, "c"), (160_000, 12_500));
}

#[test]
fn stretch_still_applies_to_a_default_sized_box() {
    // Column stack, 200 wide, align stretch: the unsized box takes the full cross size, as before.
    let g = geo(
        "elements:\n  c:\n    type: container\n    size: [200, 100]\n    layout:\n      mode: stack\n      direction: column\n      align: stretch\n    children:\n      a:\n        type: box\n        text: ab\n",
    );
    assert_eq!(size(&g, "a").0, 200_000);
}

#[test]
fn the_default_box_is_blue_with_matching_ink() {
    let l = load_with(&[], "", "elements:\n  a:\n    type: box\n    text: ab\n");
    let style =
        boxscape_core::theme::effective_style(&l, &boxscape_core::model::Id::parse("a").unwrap());
    // Blue pastel fill and its ink (default palette).
    let text = |k: &str| match style.0.get(k) {
        Some(boxscape_core::model::theme::Scalar::Text(t)) => t.clone(),
        other => panic!("{k}: {other:?}"),
    };
    assert_eq!(text("fill"), "#dbeafe");
    assert_eq!(text("text.color"), "#1f2937");
}
