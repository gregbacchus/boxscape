//! Every `limit.*` code fires, deterministically, without panic or hang (INV-S1, FR-035).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(doc: &str, limits: &Limits) -> Loaded {
    load(doc.as_bytes(), limits, &InMemoryResolver::new())
}

fn has(l: &Loaded, code: &str) -> bool {
    l.diagnostics.iter().any(|d| d.code == code)
}

const HEAD: &str = "boxscape: \"0.1\"\ntitle: T\n";

fn small() -> Limits {
    Limits::default()
}

#[test]
fn limit_size() {
    let l = Limits {
        size_bytes: 64,
        ..small()
    };
    let r = run(&format!("{HEAD}{}", "# padding\n".repeat(20)), &l);
    assert!(has(&r, "limit.size"));
}

#[test]
fn limit_depth() {
    let l = Limits {
        depth: 4,
        ..small()
    };
    let mut doc = String::from(HEAD);
    doc.push_str("elements:\n");
    for i in 0..8 {
        doc.push_str(&format!("{}e{i}:\n", "  ".repeat(i + 1)));
    }
    assert!(has(&run(&doc, &l), "limit.depth"));
}

#[test]
fn limit_elements() {
    let l = Limits {
        elements: 3,
        ..small()
    };
    let mut doc = format!("{HEAD}elements:\n");
    for i in 0..5 {
        doc.push_str(&format!("  e{i}:\n    type: box\n"));
    }
    assert!(has(&run(&doc, &l), "limit.elements"));
}

#[test]
fn limit_connectors() {
    let l = Limits {
        connectors: 1,
        ..small()
    };
    let mut doc =
        format!("{HEAD}elements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n");
    for i in 0..3 {
        doc.push_str(&format!("  c{i}:\n    from: a\n    to: b\n"));
    }
    assert!(has(&run(&doc, &l), "limit.connectors"));
}

#[test]
fn limit_string() {
    let l = Limits {
        string_bytes: 16,
        ..small()
    };
    let doc = format!("boxscape: \"0.1\"\ntitle: \"{}\"\n", "x".repeat(40));
    assert!(has(&run(&doc, &l), "limit.string"));
}

#[test]
fn limit_waypoints() {
    let l = Limits {
        waypoints: 2,
        ..small()
    };
    let mut doc = format!(
        "{HEAD}elements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n  c:\n    from: a\n    to: b\n    route:\n      via:\n"
    );
    for i in 0..4 {
        doc.push_str(&format!("        - [{i}, {i}]\n"));
    }
    assert!(has(&run(&doc, &l), "limit.waypoints"));
}

#[test]
fn limit_rules() {
    let l = Limits {
        rules_per_layer: 2,
        ..small()
    };
    let mut doc = format!("{HEAD}styles:\n");
    for i in 0..4 {
        doc.push_str(&format!(
            "  - select: .c{i}\n    set:\n      fill: \"#ffffff\"\n"
        ));
    }
    assert!(has(&run(&doc, &l), "limit.rules"));
}

#[test]
fn limit_extends_depth() {
    use boxscape_core::resolver::InMemoryResolver;
    let mut r = InMemoryResolver::new();
    for i in 0..4 {
        let next = if i < 3 {
            format!("extends:\n  - ./t{}.yaml\n", i + 1)
        } else {
            String::new()
        };
        r = r.with_theme(format!("./t{i}.yaml"), format!("boxscape: \"0.1\"\n{next}"));
    }
    let l = Limits {
        extends_depth: 2,
        ..small()
    };
    let doc = format!("{HEAD}theme:\n  - ./t0.yaml\n");
    let out = load(doc.as_bytes(), &l, &r);
    assert!(has(&out, "limit.extends_depth"), "{:?}", out.diagnostics);
}

#[test]
fn limit_ref_depth() {
    let l = Limits {
        ref_depth: 3,
        ..small()
    };
    let mut doc = format!("{HEAD}elements:\n  e0:\n    type: box\n    at: [0, 0]\n");
    for i in 1..8 {
        doc.push_str(&format!(
            "  e{i}:\n    type: box\n    at: [\"e{}.right\", 0]\n",
            i - 1
        ));
    }
    assert!(has(&run(&doc, &l), "limit.ref_depth"));
}

#[test]
fn limit_work() {
    let l = Limits {
        work: 20,
        ..small()
    };
    let mut doc = format!("{HEAD}elements:\n");
    for i in 0..200 {
        doc.push_str(&format!("  e{i}:\n    type: box\n"));
    }
    assert!(has(&run(&doc, &l), "limit.work"));
}

#[test]
fn limit_svg_check_is_available_to_later_features() {
    let l = small();
    assert!(l.check_svg(l.svg_bytes + 1).is_some());
    assert!(l.check_svg(l.svg_bytes).is_none());
}

#[test]
fn hostile_inputs_neither_panic_nor_hang() {
    let l = small();
    for doc in [
        "boxscape: \"0.1\"\n".to_string() + &"- ".repeat(10_000),
        "boxscape: \"0.1\"\nx: ".to_string() + &"[".repeat(10_000),
        "boxscape: \"0.1\"\nx: ".to_string() + &"{".repeat(10_000),
        "\0".repeat(1000),
    ] {
        let _ = run(&doc, &l);
    }
}
