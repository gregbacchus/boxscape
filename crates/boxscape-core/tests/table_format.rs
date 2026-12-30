//! Feature 008: reading, canonical form and validation of `table` and `entity` (FR-001, FR-002, FR-005).
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon::canonicalize;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Limits, Loaded, load};

fn run(body: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{body}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(body: &str) -> Vec<String> {
    let mut c: Vec<String> = run(body)
        .diagnostics
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    c.sort();
    c
}

const ERD: &str = "elements:
  users:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      email: text
  orders:
    type: entity
    title: Orders
    columns:
      id:
        type: uuid
        key: pk
      user_id:
        type: uuid
        key: [pk, fk]
        nullable: true
        references: users.id
connectors:
  c1:
    from: users.rows.id
    to: orders.rows.user_id.left
    cardinality:
      from: exactly-one
      to: zero-or-many
";

const TABLE: &str = "elements:
  prices:
    type: table
    title: Price list
    columns:
      item: Item
      price:
        header: Price
        width: 80
        align: end
    rows:
      tea:
        item: Tea
        price:
          text: \"4.00\"
          badge: new
      coffee:
        item: Coffee
    row-styles:
      tea:
        style:
          fill: \"#ffeeee\"
";

#[test]
fn erd_and_table_are_valid() {
    assert_eq!(codes(ERD), Vec::<String>::new());
    assert_eq!(codes(TABLE), Vec::<String>::new());
}

#[test]
fn canonical_form_is_a_fixed_point_and_keeps_authored_row_order() {
    for body in [ERD, TABLE] {
        let text = canonicalize(&run(body)).unwrap();
        let again = run(text.split_once("title: T\n").unwrap().1);
        assert_eq!(canonicalize(&again).unwrap(), text);
    }
    let t = canonicalize(&run(TABLE)).unwrap();
    assert!(t.find("tea:").unwrap() < t.find("coffee:").unwrap(), "{t}");
}

#[test]
fn every_problem_is_reported_at_once() {
    let got = codes(
        "elements:
  a:
    type: table
    columns:
      name: Name
      Name: Other
    rows:
      r1:
        nope: x
  e:
    type: entity
    columns:
      id:
        type: uuid
        references: ghost.id
  none:
    type: table
connectors:
  c:
    from: a.rows.zzz
    to: e.cells.id.zzz
    ends:
      from: arrow
    cardinality:
      from: exactly-one
      to: several
",
    );
    assert_eq!(
        got,
        [
            "erd.bad_cardinality",
            "erd.bad_cardinality",
            "erd.duplicate_column",
            "erd.unknown_column",
            "erd.unknown_column",
            "ref.unknown_row",
            "ref.unknown_row",
            "schema.missing_property",
        ]
    );
}

#[test]
fn rows_and_cells_count_toward_the_element_limit() {
    let limits = Limits {
        elements: 3,
        ..Limits::default()
    };
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{TABLE}");
    let l = load(doc.as_bytes(), &limits, &InMemoryResolver::new());
    assert!(l.diagnostics.iter().any(|d| d.code == "limit.elements"));
}
