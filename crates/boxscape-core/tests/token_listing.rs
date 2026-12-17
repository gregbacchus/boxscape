//! The token listing agents use to discover a theme stack's palette (feature 003, US7, FR-005b).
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
use boxscape_core::theme::{BUILTIN, TokenKind, token_catalogue, token_listing};

const ALT: &str = "theme: alt\nversion: 1\ntokens:\n  colour.brand: $colour.fill.blue\n  space.gutter: 20\n  slot.note: hello\n";

fn run(themes: &[&str], tokens: &str) -> boxscape_core::Loaded {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{head}{tokens}");
    let r = InMemoryResolver::new().with_theme("./alt.theme.yaml", ALT);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    l
}

#[test]
fn the_listing_is_complete_sorted_and_deterministic() {
    let l = run(&[], "");
    let a = token_listing(&l);
    assert_eq!(a.len(), l.themes.tokens.len());
    let names: Vec<_> = a.iter().map(|t| t.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    assert_eq!(a, token_listing(&run(&["boxscape/default@1"], "")));
}

#[test]
fn every_palette_token_has_a_purpose_and_the_default_origin() {
    let a = token_listing(&run(&[], ""));
    for hue in ["grey", "blue", "indigo", "violet", "green", "amber", "rose"] {
        for kind in ["fill", "ink"] {
            let t = a
                .iter()
                .find(|t| t.name == format!("colour.{kind}.{hue}"))
                .unwrap_or_else(|| panic!("colour.{kind}.{hue} missing"));
            assert_eq!(t.kind, TokenKind::Colour);
            assert!(
                t.purpose.as_deref().is_some_and(|p| p.contains(hue)),
                "{t:?}"
            );
            assert_eq!(t.origin, "boxscape/default@1");
        }
    }
}

#[test]
fn kinds_follow_the_namespace_and_values_are_resolved() {
    let l = run(&["./alt.theme.yaml"], "tokens:\n  stroke.mine: 3\n");
    let a = token_listing(&l);
    let get = |n: &str| {
        a.iter()
            .find(|t| t.name == n)
            .unwrap_or_else(|| panic!("{n}"))
    };
    assert_eq!(get("space.gutter").kind, TokenKind::Length);
    assert_eq!(get("slot.note").kind, TokenKind::Text);
    assert_eq!(get("font.md").kind, TokenKind::Number);
    // A reference is followed to its value, and `source` records what was written.
    let brand = get("colour.brand");
    assert_eq!(brand.source.as_deref(), Some("colour.fill.blue"));
    assert_eq!(serde_json::to_string(&brand.value).unwrap(), "\"#dbeafe\"");
    assert_eq!(brand.origin, "./alt.theme.yaml");
    assert_eq!(brand.purpose, None, "author tokens have no catalogue entry");
    assert_eq!(get("stroke.mine").origin, "diagram");
}

#[test]
fn the_catalogue_and_the_builtin_themes_agree() {
    let catalogue: Vec<String> = token_catalogue().into_iter().map(|(n, _)| n).collect();
    let mut defined = std::collections::BTreeSet::new();
    for (reference, _) in BUILTIN {
        let l = run(&[reference], "");
        defined.extend(l.themes.tokens.keys().cloned());
    }
    for n in &defined {
        assert!(catalogue.contains(n), "built-in token {n} has no purpose");
    }
    for n in &catalogue {
        assert!(
            defined.contains(n),
            "catalogue entry {n} is defined by no built-in"
        );
    }
}

#[test]
fn an_unknown_token_hint_lists_the_valid_names_of_its_namespace() {
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    style:\n      fill: $colour.nope\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "ref.unknown_token")
        .expect("ref.unknown_token");
    let hint = d.hint.as_deref().unwrap();
    assert!(
        hint.contains("colour.fill.blue") && hint.contains("colour.line"),
        "{hint}"
    );
}

#[test]
fn vivid_becomes_the_origin_of_the_colour_tokens_it_sets() {
    let a = token_listing(&run(&["boxscape/vivid@1"], ""));
    let get = |n: &str| a.iter().find(|t| t.name == n).unwrap();
    assert_eq!(get("colour.fill.blue").origin, "boxscape/vivid@1");
    assert_eq!(
        get("colour.fill.blue")
            .purpose
            .as_deref()
            .map(|p| p.contains("blue")),
        Some(true)
    );
    assert_eq!(get("space.3").origin, "boxscape/default@1");
}
