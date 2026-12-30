//! Attachment grammar, per-shape anchors, fractions (FR-022 to FR-025b, contracts/anchors.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::model::attachment::{Anchor, Attachment, Target};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(shape_block: &str, connectors: &str) -> Loaded {
    let doc = format!(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  rect:\n    type: box\n  ell:\n    type: box\n    shape: ellipse\n  dia:\n    type: box\n    shape: diamond\n  cyl:\n    type: box\n    shape: cylinder\n  card:\n    type: container\n    kind: card\n    slots:\n      header: H\n  txt:\n    type: text\n    text: hi\n{shape_block}connectors:\n{connectors}"
    );
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn conns(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .enumerate()
        .map(|(i, (a, b))| format!("  c{i}:\n    from: {a}\n    to: {b}\n"))
        .collect()
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

#[test]
fn parse_splits_target_anchor_and_fraction() {
    let a = Attachment::parse("card.header.bottom@0.25").unwrap();
    assert_eq!(a.id.as_str(), "card");
    assert_eq!(a.target, Target::Slot("header".into()));
    assert_eq!(a.anchor, Some(Anchor::Bottom));
    assert_eq!(a.fraction.unwrap().thousandths(), 250);
    assert_eq!(a.to_string(), "card.header.bottom@0.25");
    let b = Attachment::parse("web").unwrap();
    assert_eq!(
        (b.target, b.anchor, b.fraction),
        (Target::Element, None, None)
    );
    let c = Attachment::parse("t.rows.r1.right").unwrap();
    assert_eq!(c.target, Target::Row("r1".into()));
    let d = Attachment::parse("t.cells.r1.c2").unwrap();
    assert_eq!(d.target, Target::Cell("r1".into(), "c2".into()));
    assert_eq!(
        Attachment::parse("blob.ellipse@45").unwrap().anchor,
        Some(Anchor::Ellipse)
    );
    assert!(Attachment::parse("a..b").is_err());
    assert!(Attachment::parse("t.rows").is_err());
}

#[test]
fn valid_attachments_are_clean() {
    let l = run(
        "",
        &conns(&[
            ("rect", "ell"),
            ("rect.right", "ell.w"),
            ("rect.top@0.3", "cyl.top-center"),
            ("dia.ne", "dia.bottom@1"),
            ("ell.ellipse@45", "card.header.bottom"),
            ("txt.top-left", "card.center"),
            ("card.header", "rect.center"),
        ]),
    );
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
}

#[test]
fn anchors_are_checked_against_the_shape_with_choices_listed() {
    let l = run(
        "",
        &conns(&[
            ("rect.n", "rect"),
            ("ell.top-left", "ell"),
            ("rect.ellipse@45", "rect"),
            ("dia.top-left", "dia"),
            ("rect.top-center", "rect"),
        ]),
    );
    let c = codes(&l);
    assert_eq!(
        c.iter().filter(|c| *c == "ref.unknown_anchor").count(),
        5,
        "{:#?}",
        l.diagnostics
    );
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.message.contains("rect") && d.message.contains("'n'"))
        .unwrap();
    assert!(
        d.hint
            .as_ref()
            .unwrap()
            .contains("top, right, bottom, left"),
        "{d:?}"
    );
}

#[test]
fn typos_get_nearest_name_hints() {
    let l = run(
        "",
        &conns(&[("rect.rigth", "rect"), ("card.heder.bottom", "rect")]),
    );
    let a = l
        .diagnostics
        .iter()
        .find(|d| d.code == "ref.unknown_anchor")
        .unwrap();
    assert_eq!(a.hint.as_deref(), Some("Did you mean 'right'?"));
    let s = l
        .diagnostics
        .iter()
        .find(|d| d.code == "ref.unknown_slot")
        .unwrap();
    assert_eq!(s.hint.as_deref(), Some("Did you mean 'header'?"));
}

#[test]
fn fractions_are_range_checked() {
    let l = run(
        "",
        &conns(&[
            ("rect.top@1.5", "rect"),
            ("rect.left@-0.1", "rect"),
            ("rect.top@0", "rect.bottom@1"),
            ("ell.ellipse@361", "ell"),
            ("ell.ellipse@360", "ell.ellipse@0"),
        ]),
    );
    assert_eq!(
        codes(&l)
            .iter()
            .filter(|c| *c == "anchor.fraction_range")
            .count(),
        3,
        "{:#?}",
        l.diagnostics
    );
}

#[test]
fn fractions_need_a_side_or_ellipse_anchor() {
    let l = run(
        "",
        &conns(&[
            ("rect.center@0.5", "rect"),
            ("rect@0.5", "rect"),
            ("ell.n@0.2", "ell"),
        ]),
    );
    assert_eq!(
        codes(&l)
            .iter()
            .filter(|c| *c == "schema.bad_value")
            .count(),
        3,
        "{:#?}",
        l.diagnostics
    );
}

#[test]
fn row_and_cell_paths_need_a_table_or_entity() {
    let l = run(
        "",
        &conns(&[("rect.rows.r1.right", "rect"), ("rect.cells.r1.c1", "rect")]),
    );
    let rows: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "ref.unknown_row")
        .collect();
    assert_eq!(rows.len(), 2, "{:#?}", l.diagnostics);
    assert!(rows[0].hint.as_ref().unwrap().contains("table and entity"));
}

#[test]
fn four_connectors_fan_out_on_one_side_without_diagnostics() {
    let l = run(
        "",
        &conns(&[
            ("rect.top@0.2", "ell"),
            ("rect.top@0.4", "dia"),
            ("rect.top@0.6", "cyl"),
            ("rect.top@0.8", "txt"),
        ]),
    );
    assert!(l.diagnostics.is_empty(), "{:#?}", l.diagnostics);
}

#[test]
fn different_spellings_of_one_point_warn_but_identical_ones_do_not() {
    let l = run("", &conns(&[("rect.top@0.5", "ell"), ("rect.top", "dia")]));
    let w: Vec<_> = l
        .diagnostics
        .iter()
        .filter(|d| d.code == "anchor.coincident")
        .collect();
    assert_eq!(w.len(), 1, "{:#?}", l.diagnostics);
    assert!(l.is_valid());
    let same = run(
        "",
        &conns(&[("rect.top@0.5", "ell"), ("rect.top@0.5", "dia")]),
    );
    assert!(
        codes(&same).iter().all(|c| c != "anchor.coincident"),
        "{:#?}",
        same.diagnostics
    );
    let corner = run(
        "",
        &conns(&[("rect.top-left", "ell"), ("rect.top@0", "dia")]),
    );
    assert_eq!(
        codes(&corner)
            .iter()
            .filter(|c| *c == "anchor.coincident")
            .count(),
        1
    );
}
