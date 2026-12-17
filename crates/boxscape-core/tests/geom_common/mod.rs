//! Shared helpers for the geometry tests. Expected values in the tests are derived by hand.
//!
//! These helpers read every element without an `anchor` as `[start, start]`, the top-left meaning of `at`
//! that the older hand derivations assume (feature 005 made `[center, center]` the file-format default).
//! Tests of the default and of every anchor use the `*_raw` helpers, which leave the document as written.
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
use boxscape_core::model::{Body, Diagram, Element, Place};
use boxscape_core::resolver::InMemoryResolver;

/// A theme with mono 10-unit text and fixed slot layouts, so every number is easy to derive:
/// a mono glyph is 6 wide at size 10, a text line is 12.5 high.
pub const THEME: &str = "theme: t
version: 1
tokens:
  size.box.width: fit
  size.box.height: fit
rules:
  - select: box
    set:
      padding: 0
      radius: 0
  - select: box.shape-cylinder
    set:
      padding: 0
  - select: box.shape-cylinder-horizontal
    set:
      padding: 0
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
  - select: box::badge
    set:
      font.family: mono
      font.size: 10
      padding: 2
      radius: 999
      fill: \"#000000\"
      text.color: \"#ffffff\"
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

/// Sets `[start, start]` on every element that has no anchor.
fn top_left(d: &mut Diagram) {
    fn walk(e: &mut Element) {
        if e.anchor.is_none() {
            e.anchor = Some([Place::Start, Place::Start]);
        }
        if let Body::Container(c) = &mut e.body {
            for child in c.children.values_mut() {
                walk(child);
            }
        }
    }
    for e in d.elements.values_mut() {
        walk(e);
    }
}

pub fn load_doc_raw(body: &str) -> boxscape_core::Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./t.theme.yaml\n{body}");
    let r = InMemoryResolver::new().with_theme("./t.theme.yaml", THEME);
    let l = load(doc.as_bytes(), &Limits::default(), &r);
    assert!(l.is_valid(), "{:#?}\n{doc}", l.diagnostics);
    l
}

pub fn load_doc(body: &str) -> boxscape_core::Loaded {
    let mut l = load_doc_raw(body);
    if let Some(d) = &mut l.diagram {
        top_left(d);
    }
    l
}

pub fn resolution_raw(body: &str) -> Resolution {
    resolve(&load_doc_raw(body), &Limits::default())
}

pub fn resolution(body: &str) -> Resolution {
    resolve(&load_doc(body), &Limits::default())
}

pub fn geo_raw(body: &str) -> ResolvedGeometry {
    let r = resolution_raw(body);
    r.geometry
        .unwrap_or_else(|| panic!("no geometry: {:#?}", r.diagnostics))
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
