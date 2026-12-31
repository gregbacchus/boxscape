//! "Did you mean" searches every candidate name, so only the first few errors get one.
#![allow(clippy::unwrap_used, clippy::pedantic)]

use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

/// The errors of `body`, and how many of them guess at a name.
fn guesses(body: &str) -> (usize, usize) {
    let text = format!("boxscape: \"0.1\"\ntitle: T\n{body}");
    let loaded = load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    let guessed = loaded
        .diagnostics
        .iter()
        .filter(|d| {
            d.hint
                .as_deref()
                .is_some_and(|h| h.contains("Did you mean"))
        })
        .count();
    (loaded.diagnostics.len(), guessed)
}

#[test]
fn connector_typos() {
    let mut body = "elements:\n  alpha:\n    type: box\nconnectors:\n".to_string();
    for i in 0..30 {
        body.push_str(&format!("  c{i}:\n    from: alpah\n    to: alpha\n"));
    }
    assert_eq!(guesses(&body), (30, 20));
}

#[test]
fn icon_typos() {
    let mut body = "elements:\n".to_string();
    for i in 0..30 {
        body.push_str(&format!(
            "  e{i}:\n    type: icon\n    icon: lucide:databse\n"
        ));
    }
    assert_eq!(guesses(&body), (30, 20));
}

#[test]
fn row_and_class_typos() {
    let mut rows =
        "elements:\n  t:\n    type: table\n    columns:\n      name: Name\n    rows:\n".to_string();
    for i in 0..30 {
        rows.push_str(&format!("      r{i}:\n        nmae: x\n"));
    }
    assert_eq!(guesses(&rows), (30, 20));

    let mut classes = "elements:\n".to_string();
    for i in 0..30 {
        classes.push_str(&format!(
            "  e{i}:\n    type: box\n    class:\n      - gren\n"
        ));
    }
    assert_eq!(guesses(&classes), (30, 20));
}
