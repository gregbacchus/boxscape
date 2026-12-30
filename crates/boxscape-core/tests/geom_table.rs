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

const PAIR: &str = "elements:
  a:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
  b:
    type: entity
    columns:
      a_much_longer_name: timestamp
";

#[test]
fn entities_share_one_width_and_aligned_columns() {
    let g = solve(PAIR);
    let (a, b) = (&g.elements["a"], &g.elements["b"]);
    assert_eq!(size(a.abs).0, size(b.abs).0);
    let cells = |e: &boxscape_core::geom::result::ElementGeometry, row: &str| {
        let t = e.table.as_ref().unwrap();
        ["key", "name", "type"].map(|c| {
            let r = t.rows[row].cells[c].r#box;
            (((n(r.x) - n(e.abs.x)) * 1000.0).round(), n(r.w))
        })
    };
    assert_eq!(cells(a, "id"), cells(b, "a_much_longer_name"));
}

#[test]
fn a_size_opts_an_entity_out_of_the_shared_width() {
    let g = solve(&PAIR.replace(
        "  a:\n    type: entity\n",
        "  a:\n    type: entity\n    size: [fit, fit]\n",
    ));
    assert!(size(g.elements["a"].abs).0 < size(g.elements["b"].abs).0);
}

#[test]
fn the_type_column_gives_way_before_the_name_column() {
    let g = solve(
        "elements:
  e:
    type: entity
    max-width: 160
    columns:
      created_at: timestamp with time zone
",
    );
    let e = &g.elements["e"];
    assert_eq!(size(e.abs).0, 160.0);
    let row = &e.table.as_ref().unwrap().rows["created_at"];
    assert_eq!(row.cells["name"].text.as_ref().unwrap().lines.len(), 1);
    assert!(row.cells["type"].text.as_ref().unwrap().lines.len() > 1);
}

#[test]
fn tables_wrap_at_the_default_maximum_width() {
    let long = "word ".repeat(100);
    let g = solve(&format!(
        "elements:\n  t:\n    type: table\n    columns:\n      a: A\n      b: B\n    rows:\n      r:\n        a: short\n        b: {long}end\n"
    ));
    let e = &g.elements["t"];
    assert_eq!(size(e.abs).0, 360.0);
    let row = &e.table.as_ref().unwrap().rows["r"];
    assert_eq!(row.cells["a"].text.as_ref().unwrap().lines.len(), 1);
    assert!(row.cells["b"].text.as_ref().unwrap().lines.len() > 1);
}

#[test]
fn styles_set_the_maximum_width_and_the_sharing_group() {
    let styled = |extra: &str| {
        let doc = PAIR.replace(
            "  a:\n    type: entity\n",
            &format!("  a:\n    type: entity\n{extra}"),
        );
        let g = solve(&doc);
        (size(g.elements["a"].abs).0, size(g.elements["b"].abs).0)
    };
    let (a, b) = styled("    style:\n      width.share: none\n");
    assert!(a < b);
    let (a, b) = styled("    style:\n      width.share: lookup\n");
    assert!(a < b);
    // `max-width` cannot narrow a column below its longest word, so it is shown on a type that wraps.
    let g = solve(
        "elements:
  e:
    type: entity
    style:
      max-width: 160
    columns:
      created_at: timestamp with time zone
",
    );
    assert_eq!(size(g.elements["e"].abs).0, 160.0);
}

#[test]
fn column_behaviour_is_set_by_styles() {
    let g = solve(
        "  - select: table.note::column
    set:
      column.width: 80
  - select: table.price::column
    set:
      text.align: end
      min-width: 70
elements:
  t:
    type: table
    columns:
      note: n
      price: p
    rows:
      r:
        note: one two three four five
        price: '1'
",
    );
    let e = &g.elements["t"];
    let cells = &e.table.as_ref().unwrap().rows["r"].cells;
    assert_eq!(n(cells["note"].r#box.w), 80.0);
    assert_eq!(n(cells["price"].r#box.w), 70.0);
    let text = cells["price"].text.as_ref().unwrap();
    assert!(n(text.at.x) - n(cells["price"].r#box.x) > 50.0);
}

#[test]
fn wrap_priority_decides_which_column_gives_way() {
    let long = "a b c d e f g h";
    let g = solve(&format!(
        "  - select: table.first::column
    set:
      wrap.priority: none
elements:
  t:
    type: table
    max-width: 90
    columns:
      first: h
      second: h
    rows:
      r:
        first: {long}
        second: {long}
"
    ));
    let cells = &g.elements["t"].table.as_ref().unwrap().rows["r"].cells;
    assert_eq!(cells["first"].text.as_ref().unwrap().lines.len(), 1);
    assert!(cells["second"].text.as_ref().unwrap().lines.len() > 1);
}

#[test]
fn entities_and_tables_match_widths_only_among_their_own_kind() {
    let g = solve(&format!(
        "{PAIR}  t:\n    type: table\n    columns:\n      x: x\n    rows:\n      r:\n        x: y\n"
    ));
    assert!(size(g.elements["t"].abs).0 < size(g.elements["a"].abs).0);
}

#[test]
fn entity_types_are_smaller_than_names_but_in_the_same_font() {
    let g = solve("elements:\n  e:\n    type: entity\n    columns:\n      id: uuid\n");
    let cells = &g.elements["e"].table.as_ref().unwrap().rows["id"].cells;
    let text = |c: &str| cells[c].text.as_ref().unwrap();
    let font = |c: &str| serde_json::to_value(&text(c).font).unwrap();
    assert_eq!(font("type"), font("name"));
    assert!(n(text("type").height) > n(text("name").height));
}

#[test]
fn wrap_chars_add_break_points_to_a_column() {
    let body = "elements:
  t:
    type: table
    max-width: 80
    columns:
      a: h
    rows:
      r:
        a: customer_shipping_address
";
    let lines = |styles: &str| {
        let g = solve(&format!("{styles}{body}"));
        let cell = &g.elements["t"].table.as_ref().unwrap().rows["r"].cells["a"];
        cell.text.as_ref().unwrap().lines.len()
    };
    assert_eq!(lines(""), 1);
    assert_eq!(
        lines("  - select: table.a::column\n    set:\n      wrap.chars: _\n"),
        3
    );
}
