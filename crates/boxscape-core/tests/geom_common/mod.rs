//! Shared helpers for the geometry tests. Expected values in the tests are derived by hand.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use boxscape_core::diag::Diagnostic;
use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, Resolution, ResolvedGeometry};
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

/// A theme with mono 10-unit text and fixed slot layouts, so every number is easy to derive:
/// a mono glyph is 6 wide at size 10, a text line is 12.5 high.
pub const THEME: &str = "theme: t
version: 1
rules:
  - select: box
    set:
      padding: 0
      radius: 0
  - select: container
    set:
      padding: 0
      gap: 0
      radius: 0
  - select: text
    set:
      font.family: mono
      font.size: 10
  - select: box
    set:
      font.family: mono
      font.size: 10
  - select: connector
    set:
      font.family: mono
      font.size: 10
      marker.size: 8
      jump.size: 6
      route.radius: 0
containers:
  group:
    title:
      placement: top-left
      padding: 3
  card:
    header:
      placement: top
      padding: 4
    footer:
      placement: bottom
      padding: 2
  panel:
    title:
      placement: top
      padding: 4
    subtitle:
      placement: top
      padding: 2
  lane:
    header:
      placement: left
      size: 40
";

pub fn load_doc(body: &str) -> boxscape_core::Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t.theme.yaml\n{body}");
    let r = InMemoryResolver::new().with_theme("./t.theme.yaml", THEME);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:#?}\n{doc}", l.diagnostics);
    l
}

pub fn resolution(body: &str) -> Resolution {
    resolve(&load_doc(body), &Limits::default())
}

pub fn geo(body: &str) -> ResolvedGeometry {
    let r = resolution(body);
    r.geometry
        .unwrap_or_else(|| panic!("no geometry: {:#?}", r.diagnostics))
}

pub fn errors(body: &str) -> Vec<Diagnostic> {
    let r = resolution(body);
    assert!(r.geometry.is_none(), "expected failure");
    r.diagnostics
}

/// `(x, y, w, h)` in thousandths.
pub fn tup(r: &Rect) -> (i64, i64, i64, i64) {
    (
        r.x.thousandths(),
        r.y.thousandths(),
        r.w.thousandths(),
        r.h.thousandths(),
    )
}

/// The element's box in its parent's content box, in thousandths.
pub fn bx(g: &ResolvedGeometry, id: &str) -> (i64, i64, i64, i64) {
    tup(&g
        .elements
        .get(id)
        .unwrap_or_else(|| panic!("no element {id}"))
        .r#box)
}

/// The element's box in diagram space, in thousandths.
pub fn abs(g: &ResolvedGeometry, id: &str) -> (i64, i64, i64, i64) {
    tup(&g
        .elements
        .get(id)
        .unwrap_or_else(|| panic!("no element {id}"))
        .abs)
}

pub fn du(v: f64) -> i64 {
    (v * 1000.0).round() as i64
}
