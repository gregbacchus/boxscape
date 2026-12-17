//! Properties of resolution over generated documents: it never panics (INV-S2), is deterministic
//! (INV-D1), keeps coordinates in range (N1) and never overlaps auto-laid-out siblings (INV-M5).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

mod support;

use boxscape_core::canon::to_node;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::ResolvedGeometry;
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::model::container::LayoutMode;
use boxscape_core::model::element::{Body, Element};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::yaml::emit;
use proptest::prelude::*;

const LIMIT: i64 = 1_000_000_000;

fn within_range(g: &ResolvedGeometry) -> bool {
    let ok = |r: &boxscape_core::geom::result::Rect| {
        [r.x, r.y, r.w, r.h]
            .iter()
            .all(|n| n.thousandths().abs() <= LIMIT)
    };
    ok(&g.canvas)
        && g.elements
            .values()
            .all(|e| ok(&e.r#box) && ok(&e.abs) && ok(&e.content))
}

fn overlap(a: &boxscape_core::geom::result::Rect, b: &boxscape_core::geom::result::Rect) -> bool {
    let (ax1, ay1) = (
        a.x.thousandths() + a.w.thousandths(),
        a.y.thousandths() + a.h.thousandths(),
    );
    let (bx1, by1) = (
        b.x.thousandths() + b.w.thousandths(),
        b.y.thousandths() + b.h.thousandths(),
    );
    a.x.thousandths() < bx1
        && b.x.thousandths() < ax1
        && a.y.thousandths() < by1
        && b.y.thousandths() < ay1
}

/// Every pair of in-flow children of a stack, flow or grid container must not overlap.
fn check_siblings(g: &ResolvedGeometry, el: &Element) -> Result<(), String> {
    let Body::Container(c) = &el.body else {
        return Ok(());
    };
    let auto = c
        .layout
        .as_ref()
        .is_some_and(|l| l.mode != LayoutMode::None);
    if auto {
        let flow: Vec<_> = c.children.iter().filter(|(_, e)| e.at.is_none()).collect();
        for (i, (a, _)) in flow.iter().enumerate() {
            for (b, _) in flow.iter().skip(i + 1) {
                let (ra, rb) = (
                    &g.elements[&a.to_string()].abs,
                    &g.elements[&b.to_string()].abs,
                );
                if ra.w.thousandths() > 0
                    && ra.h.thousandths() > 0
                    && rb.w.thousandths() > 0
                    && rb.h.thousandths() > 0
                    && overlap(ra, rb)
                {
                    return Err(format!("{a} and {b} overlap"));
                }
            }
        }
    }
    for child in c.children.values() {
        check_siblings(g, child)?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn resolution_is_total_deterministic_in_range_and_overlap_free(d in support::generate::diagram()) {
        let text = emit(&to_node(&d));
        let l = load(text.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        prop_assert!(l.is_valid(), "{:?}\n{}", l.diagnostics, text);
        let r1 = resolve(&l, &Limits::default());
        let r2 = resolve(&l, &Limits::default());
        prop_assert_eq!(serde_json::to_string(&r1).unwrap(), serde_json::to_string(&r2).unwrap());
        if let Some(g) = &r1.geometry {
            prop_assert!(within_range(g));
            prop_assert!(r1.diagnostics.iter().all(|x| x.severity != boxscape_core::diag::Severity::Error));
            let diagram = l.diagram.as_ref().unwrap();
            for el in diagram.elements.values() {
                if let Err(e) = check_siblings(g, el) {
                    prop_assert!(false, "{e}\n{text}");
                }
            }
        } else {
            prop_assert!(r1.diagnostics.iter().any(|x| x.severity == boxscape_core::diag::Severity::Error));
        }
    }
}

fn resolve_text(doc: &str) -> String {
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let out = resolve(&loaded, &Limits::default());
    serde_json::to_string(&out).unwrap()
}

/// SC-004: a thousand resolutions of a document with routes, hops and markers are byte-identical.
#[test]
fn a_thousand_resolutions_are_byte_identical() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/connectors/markers-routes-jumps.boxscape.yaml");
    let doc = std::fs::read_to_string(path).unwrap();
    let first = resolve_text(&doc);
    assert!(first.contains("\"geometry\""), "example no longer resolves");
    for _ in 0..1000 {
        assert_eq!(resolve_text(&doc), first);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// INV-S1/S2: extreme sizes, percent chains and deep nesting give geometry or a structured error,
    /// never a panic, and any coordinate stays within the range limit.
    #[test]
    fn extreme_documents_never_panic_or_overflow(
        w in prop::sample::select(vec![0_i64, 1, 999_999_999, 1_000_000_000, 2_000_000_000, 9_000_000_000_000]),
        depth in 1_usize..12,
        pct in 0_i64..2000,
    ) {
        let mut doc = String::from("boxscape: \"0.1\"\ntitle: T\nelements:\n");
        let mut indent = 2;
        for d in 0..depth {
            let pad = " ".repeat(indent);
            doc.push_str(&format!("{pad}n{d}:\n{pad}  type: container\n{pad}  size: [{w}, \"{pct}%\"]\n{pad}  padding: 3\n{pad}  children:\n"));
            indent += 6;
        }
        let pad = " ".repeat(indent);
        doc.push_str(&format!("{pad}leaf:\n{pad}  type: box\n{pad}  size: [fill, \"{pct}%\"]\n"));
        let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
        let out = resolve(&loaded, &Limits::default());
        match &out.geometry {
            Some(g) => prop_assert!(within_range(g)),
            None => prop_assert!(out.diagnostics.iter().all(|d| !d.code.is_empty())),
        }
    }
}
