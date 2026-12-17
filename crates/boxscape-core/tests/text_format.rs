//! The box `text` map in the file format (feature 006, FR-001 to FR-005, FR-025; contracts/part-values.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon::canonical_text;
use boxscape_core::limits::Limits;
use boxscape_core::model::{Body, Id, PartMap, Position};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(body: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n{body}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

fn canon(l: &Loaded) -> String {
    canonical_text(l.diagram.as_ref().unwrap())
}

fn text(l: &Loaded) -> PartMap {
    match &l.diagram.as_ref().unwrap().elements[&Id::parse("a").unwrap()].body {
        Body::Box { text, .. } => text.clone().unwrap(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_string_is_the_center_text() {
    let l = run("    text: Foo\n");
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    assert_eq!(text(&l).only_plain(Position::Center), Some("Foo"));
}

#[test]
fn all_nine_positions_are_read_on_a_rectangle() {
    let body: String = Position::ALL
        .iter()
        .map(|p| format!("      {}: x\n", p.as_str()))
        .collect();
    let l = run(&format!("    text:\n{body}"));
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    assert_eq!(text(&l).0.len(), 9);
}

#[test]
fn a_center_only_map_has_the_canonical_form_of_the_string() {
    for body in [
        "    text:\n      center: Foo\n",
        "    text:\n      center:\n        text: Foo\n",
        "    text: Foo\n",
    ] {
        assert!(canon(&run(body)).contains("    text: Foo\n"), "{body}");
    }
}

#[test]
fn entries_are_written_in_reading_order_and_round_trip() {
    let l = run(
        "    text:\n      bottom-right: e\n      center: c\n      top-left: a\n      left: l\n",
    );
    let c = canon(&l);
    let pos = |k: &str| c.find(&format!("      {k}:")).unwrap();
    assert!(
        pos("top-left") < pos("left")
            && pos("left") < pos("center")
            && pos("center") < pos("bottom-right"),
        "{c}"
    );
    let again = load(c.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert_eq!(canon(&again), c);
}

#[test]
fn a_styled_zone_keeps_class_and_style_in_canonical_order() {
    let l = run(
        "    text:\n      center: Name\n      bottom-right:\n        style:\n          text.color: $color.text-muted\n          font.size: 10\n        text: v2\n        class:\n          - small\n",
    );
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let c = canon(&l);
    let t = c.find("        text: v2").unwrap();
    let k = c.find("        class:").unwrap();
    let s = c.find("        style:").unwrap();
    assert!(t < k && k < s, "{c}");
}

#[test]
fn a_diamond_or_ellipse_takes_only_center() {
    for shape in ["diamond", "ellipse"] {
        let l = run(&format!(
            "    shape: {shape}\n    text:\n      top-left: x\n"
        ));
        assert_eq!(codes(&l), vec!["schema.unsupported_position"], "{shape}");
        let hint = l.diagnostics[0].hint.clone().unwrap();
        assert!(hint.contains("center"), "{hint}");
        assert!(run(&format!("    shape: {shape}\n    text:\n      center: x\n")).is_valid());
    }
}

#[test]
fn cylinders_take_all_nine() {
    for shape in ["cylinder", "cylinder-horizontal", "rounded"] {
        let l = run(&format!(
            "    shape: {shape}\n    text:\n      top-left: x\n      bottom-right: y\n"
        ));
        assert!(l.is_valid(), "{shape}: {:?}", l.diagnostics);
    }
}

#[test]
fn start_end_keys_are_not_positions() {
    let l = run("    text:\n      start-start: x\n");
    assert_eq!(codes(&l), vec!["schema.bad_enum"]);
    let hint = l.diagnostics[0].hint.clone().unwrap();
    assert!(
        hint.contains("anchor") && hint.contains("top-left"),
        "{hint}"
    );
}

#[test]
fn empty_maps_and_empty_zone_values_are_errors_but_a_plain_empty_string_still_is_not() {
    assert_eq!(codes(&run("    text: {}\n")), vec!["schema.bad_value"]);
    assert_eq!(
        codes(&run("    text:\n      top: \"\"\n")),
        vec!["schema.bad_value"]
    );
    // Unchanged behavior for existing documents.
    assert!(run("    text: \"\"\n").is_valid());
}

#[test]
fn a_zone_style_accepts_only_text_properties() {
    let l = run(
        "    text:\n      top:\n        text: x\n        style:\n          fill: \"#ff0000\"\n",
    );
    assert_eq!(codes(&l), vec!["schema.unsupported_property"]);
    let hint = l.diagnostics[0].hint.clone().unwrap();
    assert!(
        hint.contains("text.color") && !hint.contains("fill"),
        "{hint}"
    );
}

#[test]
fn a_text_element_still_takes_a_string_only() {
    let doc =
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: text\n    text:\n      top: x\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(
        codes(&l).contains(&"schema.wrong_type".to_string()),
        "{:?}",
        l.diagnostics
    );
}
