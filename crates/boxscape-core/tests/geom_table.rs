//! Feature 008: table geometry and row attachment. Mono 10: a glyph is 6 wide, a line 12.5 high.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::geom::resolve;
use boxscape_core::geom::result::{Rect, ResolvedGeometry};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, load};

const STYLES: &str = "styles:
  - select: table
    set:
      font.family: mono
      font.size: 10
      font.weight: 400
  - select: entity
    set:
      font.family: mono
      font.size: 10
      font.weight: 400
  - select: table::cell
    set:
      padding: 2
  - select: table::header
    set:
      padding: 2
      font.weight: 400
";

fn solve(body: &str) -> ResolvedGeometry {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{STYLES}{body}");
    let loaded = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    let r = resolve(&loaded, &Limits::default());
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    r.geometry.unwrap()
}

fn n(v: boxscape_core::value::Num) -> f64 {
    v.thousandths() as f64 / 1000.0
}
fn size(r: Rect) -> (f64, f64) {
    (n(r.w), n(r.h))
}

const TABLE: &str = "elements:
  t:
    type: table
    columns:
      a: ab
      b:
        header: h
        width: 60
    rows:
      r1:
        a: abcd
        b: hello world x
      r2:
        a: x
";

#[test]
fn fit_and_fixed_columns_and_row_heights() {
    let g = solve(TABLE);
    let e = &g.elements["t"];
    let t = e.table.as_ref().unwrap();
    assert_eq!(size(e.abs), (88.0, 16.5 + 29.0 + 16.5));
    let header = t.header.as_ref().unwrap();
    assert_eq!(size(header.r#box), (88.0, 16.5));
    let r1 = &t.rows["r1"];
    assert_eq!(size(r1.r#box), (88.0, 29.0));
    assert_eq!(size(r1.cells["a"].r#box), (28.0, 29.0));
    assert_eq!(r1.cells["b"].text.as_ref().unwrap().lines.len(), 2);
    assert_eq!(n(t.rows["r2"].r#box.y) - n(e.abs.y), 45.5);
    assert!(t.rows["r2"].cells["b"].text.is_none());
}

#[test]
fn a_fill_column_takes_the_rest_of_a_fixed_table() {
    let g = solve(
        "elements:
  t:
    type: table
    size: [200, 40]
    columns:
      a:
        width: 50
      b:
        width: fill
    rows:
      r:
        a: x
",
    );
    let t = g.elements["t"].table.as_ref().unwrap();
    assert_eq!(n(t.rows["r"].cells["b"].r#box.w), 150.0);
    assert!(t.header.is_none());
}

#[test]
fn row_ends_attach_to_the_facing_side_at_the_row_middle() {
    let g = solve(
        "elements:
  a:
    type: entity
    at: [0, 0]
    anchor: [start, start]
    columns:
      id: int
      other: int
  b:
    type: entity
    at: [300, 0]
    anchor: [start, start]
    columns:
      a_id: int
connectors:
  c:
    from: a.rows.other
    to: b.rows.a_id
",
    );
    let a = g.elements["a"].table.as_ref().unwrap().rows["other"].r#box;
    let b = g.elements["b"].table.as_ref().unwrap().rows["a_id"].r#box;
    let c = &g.connectors["c"];
    let from = c.start.point;
    assert_eq!(n(from.x), n(a.x) + n(a.w));
    assert_eq!(n(from.y), n(a.y) + n(a.h) / 2.0);
    assert_eq!(n(c.end.point.x), n(b.x));
}

#[test]
fn entities_have_a_key_column_only_when_needed() {
    let g = solve(
        "elements:
  e:
    type: entity
    columns:
      id:
        type: int
        key: pk
      name:
        type: text
        nullable: true
",
    );
    let t = g.elements["e"].table.as_ref().unwrap();
    assert_eq!(
        t.title.as_ref().unwrap().text.as_ref().unwrap().lines[0].text,
        "e"
    );
    let id = &t.rows["id"];
    assert_eq!(id.cells["key"].text.as_ref().unwrap().lines[0].text, "PK");
    let name = &t.rows["name"];
    assert!(name.cells["key"].text.is_none());
    assert_eq!(
        name.cells["type"].text.as_ref().unwrap().lines[0].text,
        "text?"
    );
}
