//! INV-S1, INV-D1: resource use follows the changed regions.
#![allow(clippy::unwrap_used, clippy::format_push_string)]
use boxscape_core::{Limits, render, resolver::InMemoryResolver};

fn draw(doc: &str) {
    let image = render::png(
        doc.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
        false,
    )
    .unwrap();
    assert!(
        image.diagnostics.is_empty(),
        "{:?}",
        image.diagnostics.first()
    );
}
#[test]
fn shared_clip_on_fifty_children() {
    let mut doc = String::from(
        "boxscape: \"0.1\"\ntitle: Test\ncanvas:\n  size: [1000, 1000]\nelements:\n  p:\n    type: container\n    clip: true\n    size: [900, 900]\n    at: [500, 500]\n    children:\n",
    );
    for i in 0..50 {
        doc.push_str(&format!(
            "      a{i}:\n        type: box\n        at: [{}, {}]\n        size: [60, 50]\n",
            i % 8 * 100 + 50,
            i / 8 * 100 + 50
        ));
    }
    draw(&doc);
}
#[test]
fn label_gaps_on_large_canvas() {
    labeled(4096, 3);
}
#[test]
fn many_label_gaps() {
    labeled(1000, 50);
}
fn labeled(size: u32, n: u32) {
    let mut doc =
        format!("boxscape: \"0.1\"\ntitle: Test\ncanvas:\n  size: [{size}, {size}]\nelements:\n");
    for i in 0..=n {
        doc.push_str(&format!("  e{i}:\n    type: box\n    size: [12, 12]\n"));
    }
    doc.push_str("connectors:\n");
    for i in 1..=n {
        doc.push_str(&format!(
            "  c{i}:\n    from: e{}.right\n    to: e{i}.left\n    labels:\n      - text: OK\n",
            i - 1
        ));
    }
    draw(&doc);
}

#[test]
fn sparse_links_fit_a_linear_geometry_budget() {
    let mut doc = String::from("boxscape: \"0.1\"\ntitle: Sparse\nelements:\n");
    for i in 0..100 {
        doc.push_str(&format!("  e{i}:\n    type: box\n    size: [20, 20]\n"));
    }
    doc.push_str("connectors:\n");
    for i in 1..100 {
        doc.push_str(&format!(
            "  c{i}:\n    from: e{}.right\n    to: e{i}.left\n    labels:\n      - text: OK\n",
            i - 1
        ));
    }
    let mut limits = Limits::default();
    let loaded = boxscape_core::load(doc.as_bytes(), &limits, &InMemoryResolver::new());
    limits.work = 4000;
    let resolved = boxscape_core::geom::resolve(&loaded, &limits);
    assert!(resolved.is_ok(), "{:?}", resolved.diagnostics.first());
}

#[test]
fn dense_overlap_diagnostics_are_bounded() {
    let mut doc = String::from(
        "boxscape: \"0.1\"\ntitle: Dense\nelements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n",
    );
    for i in 0..50 {
        doc.push_str(&format!(
            "  c{i}:\n    from: a.right@0.5\n    to: b.left@0.5\n"
        ));
    }
    let mut limits = Limits::default();
    let loaded = boxscape_core::load(doc.as_bytes(), &limits, &InMemoryResolver::new());
    assert!(loaded.is_valid(), "{:?}", loaded.diagnostics.first());
    limits.work = 10_000;
    let result = boxscape_core::geom::resolve(&loaded, &limits);
    assert!(result.geometry.is_none());
    assert!(result.diagnostics.iter().any(|d| d.code == "limit.work"));
    assert!(result.diagnostics.len() < 50);
}
