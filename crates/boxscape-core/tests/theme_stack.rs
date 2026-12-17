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

#[test]
fn compact_alone_equals_default_then_compact() {
    let a = run(&["boxscape/compact@1"]);
    let b = run(&["boxscape/default@1", "boxscape/compact@1"]);
    let c = run(&["boxscape/compact@1", "boxscape/default@1"]);
    assert_eq!(style(&a), style(&b));
    assert_eq!(style(&b), style(&c));
    assert_eq!(a.themes.tokens, b.themes.tokens);
    assert_eq!(b.themes.tokens, c.themes.tokens);
}

#[test]
fn compact_changes_size_not_colour() {
    let d = style(&run(&[]));
    let c = style(&run(&["boxscape/compact@1"]));
    let get = |s: &boxscape_core::model::Style, k: &str| s.0.get(k).cloned();
    assert_eq!(get(&c, "fill"), get(&d, "fill"));
    assert_ne!(get(&c, "padding"), get(&d, "padding"));
}

#[test]
fn compact_and_vivid_both_apply() {
    let l = run(&[
        "boxscape/default@1",
        "boxscape/compact@1",
        "boxscape/vivid@1",
    ]);
    let t = &l.themes.tokens;
    assert_eq!(
        t.get("space.3"),
        run(&["boxscape/compact@1"]).themes.tokens.get("space.3")
    );
    assert_eq!(
        t.get("colour.fill.blue"),
        run(&["boxscape/vivid@1"])
            .themes
            .tokens
            .get("colour.fill.blue")
    );
}

fn area(themes: &[&str]) -> f64 {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let mut body = String::from("elements:\n");
    for o in 0..3 {
        body += &format!(
            "  o{o}:\n    type: container\n    children:\n      i{o}:\n        type: container\n        children:\n          j{o}:\n            type: container\n            children:\n"
        );
        for k in 0..4 {
            if o == 2 && k > 1 {
                break;
            }
            body += &format!(
                "              b{o}{k}:\n                type: box\n                text: Box {o}{k}\n"
            );
        }
    }
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{head}{body}");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}\n{doc}", l.diagnostics);
    let g = boxscape_core::geom::resolve(&l, &Limits::default())
        .geometry
        .expect("geometry");
    (g.canvas.w.thousandths() as f64 / 1000.0) * (g.canvas.h.thousandths() as f64 / 1000.0)
}

#[test]
fn compact_is_at_most_seventy_percent_of_default() {
    let r = area(&["boxscape/compact@1"]) / area(&[]);
    assert!(r <= 0.70, "ratio {r}");
}

#[test]
fn fractional_font_size_is_deterministic() {
    let a = area(&["boxscape/compact@1"]);
    assert_eq!(a, area(&["boxscape/compact@1"]));
}
