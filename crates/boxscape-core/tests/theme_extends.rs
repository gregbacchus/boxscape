//! Theme `extends`, tokens, cycles, and depth (FR-020, FR-021).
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

fn run(doc: &str, r: &InMemoryResolver) -> boxscape_core::Loaded {
    load(doc.as_bytes(), &Limits::default(), r)
}

fn codes(l: &boxscape_core::Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

const DOC: &str =
    "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./a.theme.yaml\nelements:\n  x:\n    type: box\n";

#[test]
fn later_extends_override_earlier_and_own_rules_override_extends() {
    let r = InMemoryResolver::new()
        .with_theme("./a.theme.yaml", "theme: a\nextends:\n  - ./b.theme.yaml\n  - ./c.theme.yaml\nrules:\n  - select: box\n    set:\n      stroke: \"#aaaaaa\"\n")
        .with_theme("./b.theme.yaml", "theme: b\nrules:\n  - select: box\n    set:\n      fill: \"#bbbbbb\"\n      stroke: \"#bbbbbb\"\n      opacity: 0.1\n")
        .with_theme("./c.theme.yaml", "theme: c\nrules:\n  - select: box\n    set:\n      fill: \"#cccccc\"\n      stroke: \"#cccccc\"\n");
    let l = run(DOC, &r);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let s = effective_style(&l, &Id::parse("x").unwrap()).0;
    assert_eq!(
        s.get("fill"),
        Some(&Scalar::Text("#cccccc".into())),
        "c overrides b"
    );
    assert_eq!(
        s.get("stroke"),
        Some(&Scalar::Text("#aaaaaa".into())),
        "a overrides its extends"
    );
    assert!(
        s.contains_key("opacity"),
        "b's own property survives the merge"
    );
}

#[test]
fn tokens_merge_by_name_with_later_winning() {
    let r = InMemoryResolver::new()
        .with_theme("./a.theme.yaml", "theme: a\nextends:\n  - ./b.theme.yaml\ntokens:\n  colour.x: \"#111111\"\nrules:\n  - select: box\n    set:\n      fill: $colour.x\n      stroke: $colour.y\n")
        .with_theme("./b.theme.yaml", "theme: b\ntokens:\n  colour.x: \"#999999\"\n  colour.y: \"#222222\"\n");
    let l = run(DOC, &r);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let s = effective_style(&l, &Id::parse("x").unwrap()).0;
    assert_eq!(s.get("fill"), Some(&Scalar::Text("#111111".into())));
    assert_eq!(s.get("stroke"), Some(&Scalar::Text("#222222".into())));
}

#[test]
fn extends_cycle_is_reported() {
    let r = InMemoryResolver::new()
        .with_theme("./a.theme.yaml", "theme: a\nextends:\n  - ./b.theme.yaml\n")
        .with_theme("./b.theme.yaml", "theme: b\nextends:\n  - ./a.theme.yaml\n");
    assert!(codes(&run(DOC, &r)).contains(&"theme.cycle".to_string()));
}

#[test]
fn extends_depth_is_limited() {
    let mut r = InMemoryResolver::new();
    for i in 0..12 {
        let next = if i < 11 {
            format!("extends:\n  - ./t{}.theme.yaml\n", i + 1)
        } else {
            String::new()
        };
        r = r.with_theme(format!("./t{i}.theme.yaml"), format!("theme: t{i}\n{next}"));
    }
    let doc = "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t0.theme.yaml\nelements:\n  x:\n    type: box\n";
    assert!(codes(&run(doc, &r)).contains(&"limit.extends_depth".to_string()));
}

#[test]
fn unknown_themes_get_hints_and_unresolved_externals_are_errors() {
    let r = InMemoryResolver::new();
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\ntheme:\n  - boxscape/defalt@1\n  - ./missing.theme.yaml\n",
        &r,
    );
    let c = codes(&l);
    assert!(c.contains(&"ref.unknown_theme".to_string()), "{c:?}");
    assert!(c.contains(&"ref.unresolved_external".to_string()), "{c:?}");
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "ref.unknown_theme")
        .unwrap();
    assert_eq!(
        d.hint.as_deref(),
        Some("Did you mean 'boxscape/default@1'?")
    );
}

#[test]
fn token_cycles_and_unknown_tokens_are_reported() {
    let r = InMemoryResolver::new().with_theme(
        "./a.theme.yaml",
        "theme: a\ntokens:\n  colour.a: $colour.b\n  colour.b: $colour.a\nrules:\n  - select: box\n    set:\n      fill: $colour.zzz\n",
    );
    let c = codes(&run(DOC, &r));
    assert!(c.contains(&"theme.token_cycle".to_string()), "{c:?}");
    assert!(c.contains(&"ref.unknown_token".to_string()), "{c:?}");
}

#[test]
fn bad_selectors_and_values_in_a_theme_are_located_in_that_theme() {
    let r = InMemoryResolver::new().with_theme(
        "./a.theme.yaml",
        "theme: a\nrules:\n  - select: box > \n    set:\n      fill: red\n      zoom: 3\n      stroke: \"url(x)\"\n",
    );
    let l = run(DOC, &r);
    let c = codes(&l);
    for want in [
        "theme.bad_selector",
        "schema.wrong_type",
        "schema.unknown_property",
        "theme.unsafe_value",
    ] {
        assert!(c.contains(&want.to_string()), "{want} in {c:?}");
    }
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "theme.bad_selector")
        .unwrap();
    assert!(
        d.location
            .as_ref()
            .unwrap()
            .path
            .starts_with("theme[./a.theme.yaml]"),
        "{d:?}"
    );
}
