//! WCAG contrast of every built-in color pairing (feature 003, contracts/builtin-themes.md rule 5).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::model::Scalar;
use boxscape_core::resolver::InMemoryResolver;

fn lum(hex: &str) -> f64 {
    let c = |i: usize| {
        let v = f64::from(u8::from_str_radix(&hex[1 + i * 2..3 + i * 2], 16).unwrap()) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * c(0) + 0.7152 * c(1) + 0.0722 * c(2)
}

fn ratio(a: &str, b: &str) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn check(themes: &[&str]) {
    let list: String = themes.iter().map(|t| format!("  - {t}\n")).collect();
    let head = if themes.is_empty() {
        String::new()
    } else {
        format!("theme:\n{list}")
    };
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{head}");
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let t = |k: &str| match l.themes.tokens.get(k) {
        Some(Scalar::Text(v)) => v.clone(),
        o => panic!("{k}: {o:?}"),
    };
    let mut pairs = vec![];
    for h in ["gray", "blue", "indigo", "violet", "green", "amber", "rose"] {
        pairs.push((format!("color.ink.{h}"), format!("color.fill.{h}")));
    }
    // The default badge: canvas-colored text on the text-colored pill (feature 006).
    pairs.push(("color.canvas".to_string(), "color.text".to_string()));
    for bg in ["color.canvas", "color.container.fill"] {
        pairs.push(("color.text".to_string(), bg.to_string()));
    }
    // vivid's gray fill is mid-tone with white ink; plain text is never drawn on it (R9a).
    if !themes.contains(&"boxscape/vivid@1") {
        pairs.push(("color.text".to_string(), "color.fill.gray".to_string()));
    }
    for (fg, bg) in pairs {
        let r = ratio(&t(&fg), &t(&bg));
        assert!(r >= 4.5, "{themes:?}: {fg} on {bg} is {r:.2}");
    }
}

#[test]
fn every_pairing_meets_aa() {
    check(&[]);
    check(&["boxscape/vivid@1"]);
    check(&["boxscape/night@1"]);
}
