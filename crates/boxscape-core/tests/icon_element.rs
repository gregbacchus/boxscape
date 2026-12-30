//! Feature 010: the `icon` element.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, ResolvedGeometry};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

fn doc(elements: &str) -> String {
    format!("boxscape: \"0.1\"\ntitle: T\n\nelements:\n{elements}")
}

fn run(text: &str) -> (Option<ResolvedGeometry>, Vec<(String, String)>) {
    let loaded = load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    let r = resolve(&loaded, &Limits::default());
    let d = r
        .diagnostics
        .iter()
        .map(|d| (d.code.to_string(), d.hint.clone().unwrap_or_default()))
        .collect();
    (r.geometry, d)
}

fn r(r: Rect) -> [i64; 4] {
    [r.x, r.y, r.w, r.h].map(boxscape_core::value::Num::thousandths)
}

#[test]
fn an_icon_is_48_square_and_a_caption_goes_below_it() {
    let (g, d) = run(&doc(
        "  a:\n    type: icon\n    icon: lucide:globe\n  b:\n    type: icon\n    icon: aws:aws-lambda\n    text: Resize images\n",
    ));
    assert!(d.is_empty(), "{d:?}");
    let g = g.unwrap();
    let a = r(g.elements["a"].abs);
    assert_eq!([a[2], a[3]], [48_000, 48_000]);
    let b = &g.elements["b"];
    let (bx, icon) = (r(b.abs), r(b.icon.as_ref().unwrap().r#box));
    assert_eq!([icon[2], icon[3]], [48_000, 48_000]);
    assert!(bx[3] > 48_000 && bx[2] > 48_000);
    assert_eq!(icon[0] - bx[0], (bx[2] - 48_000) / 2);
    assert!(b.text.as_ref().unwrap().at.y.thousandths() >= icon[1] + icon[3]);
}

#[test]
fn an_unknown_icon_is_an_error_with_suggestions() {
    let (g, d) = run(&doc("  a:\n    type: icon\n    icon: lucide:glob\n"));
    assert!(g.is_none());
    assert_eq!(d[0].0, "ref.unknown_icon");
    assert!(d[0].1.contains("lucide:globe"), "{d:?}");
}

#[test]
fn canonical_form_round_trips() {
    let text = doc("  a:\n    type: icon\n    icon: lucide:globe\n    text: Web\n");
    let loaded = load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    assert!(loaded.diagnostics.is_empty(), "{:?}", loaded.diagnostics);
    assert_eq!(canon::canonicalize(&loaded).unwrap(), text);
}

#[test]
fn icons_are_drawn() {
    let text = doc("  a:\n    type: icon\n    icon: aws:aws-lambda\n");
    let png = boxscape_core::render::png(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
        false,
    )
    .unwrap();
    let image = tiny_skia::Pixmap::decode_png(&png.bytes).unwrap();
    // AWS Lambda's tile is orange.
    assert!(
        image
            .pixels()
            .iter()
            .any(|p| p.red() > 180 && (60..180).contains(&p.green()) && p.blue() < 80)
    );
}

#[test]
fn connectors_meet_the_icon_not_its_caption() {
    let (g, d) = run(&doc(
        "  a:\n    type: icon\n    icon: lucide:user\n    text: A much longer caption\n  b:\n    type: icon\n    icon: lucide:user\n    at: [300, 0]\nconnectors:\n  c:\n    from: a\n    to: b\n",
    ));
    assert!(d.is_empty(), "{d:?}");
    let g = g.unwrap();
    let icon = r(g.elements["a"].icon.as_ref().unwrap().r#box);
    let start = g.connectors["c"].start;
    assert_eq!(start.point.x.thousandths(), icon[0] + icon[2]);
    assert_eq!(start.point.y.thousandths(), icon[1] + icon[3] / 2);
}
