//! SC-005: a generated 5 000-element document with connectors resolves in under 5 s.
//! Ignored by default; run with `cargo test --release -p boxscape-core --test geom_perf -- --ignored`.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::time::Instant;

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

#[test]
#[ignore = "performance check; run in release mode"]
fn five_thousand_elements_resolve_in_under_five_seconds() {
    let mut doc = String::from(
        "boxscape: \"0.1\"\ntitle: Big\ntheme:\n  - boxscape/default@1\nelements:\n  grid:\n    type: container\n    size: [fit, fit]\n    layout:\n      mode: grid\n      columns: 70\n      gap: 12\n    children:\n",
    );
    for i in 0..5000 {
        doc.push_str(&format!(
            "      e{i}:\n        type: box\n        text: Element {i}\n        size: [60, 24]\n"
        ));
    }
    doc.push_str("connectors:\n");
    for i in 1..std::env::var("NC")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5000)
    {
        doc.push_str(&format!("  c{i}:\n    from: e{}\n    to: e{i}\n", i - 1));
    }
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(
        l.is_valid(),
        "{:?}",
        l.diagnostics.iter().take(3).collect::<Vec<_>>()
    );
    let start = Instant::now();
    let out = resolve(&l, &Limits::default());
    let took = start.elapsed();
    assert!(
        out.geometry.is_some(),
        "{:?}",
        out.diagnostics.iter().take(3).collect::<Vec<_>>()
    );
    assert!(took.as_secs_f64() < 5.0, "resolve took {took:?}");
}

#[test]
#[ignore = "performance check; run in release mode"]
fn five_thousand_boxes_with_badges_and_zones_resolve_in_under_five_seconds() {
    let mut doc = String::from(
        "boxscape: \"0.1\"\ntitle: Big\ntheme:\n  - boxscape/default@1\nelements:\n  grid:\n    type: container\n    size: [fit, fit]\n    layout:\n      mode: grid\n      columns: 70\n      gap: 12\n    children:\n",
    );
    for i in 0..5000 {
        doc.push_str(&format!(
            "      e{i}:\n        type: box\n        size: [fit, fit]\n        badge: \"{i}\"\n        text:\n          top-left: Element {i}\n          center: body\n          bottom-right: v{i}\n"
        ));
    }
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(
        l.is_valid(),
        "{:?}",
        l.diagnostics.iter().take(3).collect::<Vec<_>>()
    );
    let start = Instant::now();
    let out = resolve(&l, &Limits::default());
    let took = start.elapsed();
    assert!(out.geometry.is_some());
    assert!(took.as_secs_f64() < 5.0, "resolve took {took:?}");
}
