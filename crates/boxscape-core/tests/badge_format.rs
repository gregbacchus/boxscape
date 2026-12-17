//! The box `badge` property in the file format (feature 006, FR-006 to FR-011, contracts/part-values.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon::canonical_text;
use boxscape_core::limits::Limits;
use boxscape_core::model::{Body, Id, Position};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(body: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n{body}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn canon(l: &Loaded) -> String {
    canonical_text(l.diagram.as_ref().unwrap())
}

fn codes(l: &Loaded) -> Vec<String> {
    l.diagnostics.iter().map(|d| d.code.clone()).collect()
}

fn badge(l: &Loaded) -> boxscape_core::model::PartMap {
    match &l.diagram.as_ref().unwrap().elements[&Id::parse("a").unwrap()].body {
        Body::Box { badge, .. } => badge.clone().unwrap(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_string_badge_sits_at_top_right() {
    let l = run("    badge: \"3\"\n");
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    assert_eq!(badge(&l).only_plain(Position::TopRight), Some("3"));
}

#[test]
fn a_map_badge_has_a_part_per_position_with_class_and_style() {
    let l = run(
        "    badge:\n      bottom-left: NEW\n      top-right:\n        text: \"3\"\n        class:\n          - rose\n        style:\n          font.size: 10\n",
    );
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let b = badge(&l);
    assert_eq!(b.0[&Position::BottomLeft].text, "NEW");
    let tr = &b.0[&Position::TopRight];
    assert_eq!(tr.class, vec!["rose".to_string()]);
    assert!(tr.style.is_some());
}

#[test]
fn canonical_form_is_the_string_when_plain_and_reading_order_otherwise() {
    let l = run("    badge:\n      top-right: \"3\"\n");
    assert!(canon(&l).contains("    badge: \"3\"\n"), "{}", canon(&l));
    let l = run("    badge:\n      bottom: B\n      top-left: A\n");
    let c = canon(&l);
    let a = c.find("top-left").unwrap();
    let b = c.find("bottom:").unwrap();
    assert!(a < b, "{c}");
    // Reading what was written gives the same canonical text (INV-M1).
    let again = c.clone();
    let l2 = load(
        again.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    assert_eq!(canon(&l2), c);
}

#[test]
fn empty_values_and_line_breaks_are_bad_values() {
    for body in [
        "    badge: \"\"\n",
        "    badge: {}\n",
        "    badge: \"a\\nb\"\n",
        "    badge:\n      top: \"\"\n",
    ] {
        let l = run(body);
        assert_eq!(
            codes(&l),
            vec!["schema.bad_value"],
            "{body}: {:?}",
            l.diagnostics
        );
    }
}

#[test]
fn an_unknown_position_lists_the_nine_names_and_explains_start_end() {
    let l = run("    badge:\n      start-end: x\n");
    assert_eq!(codes(&l), vec!["schema.bad_enum"]);
    let hint = l.diagnostics[0].hint.clone().unwrap();
    assert!(
        hint.contains("top-left") && hint.contains("bottom-right"),
        "{hint}"
    );
    assert!(hint.contains("anchor"), "{hint}");
}

#[test]
fn center_is_not_an_outline_position() {
    let l = run("    badge:\n      center: x\n");
    assert_eq!(codes(&l), vec!["schema.unsupported_position"]);
    assert!(l.diagnostics[0].hint.clone().unwrap().contains("top-right"));
}

#[test]
fn a_diamond_has_no_corner_for_the_default_badge() {
    let l = run("    shape: diamond\n    badge: \"3\"\n");
    assert_eq!(codes(&l), vec!["schema.unsupported_position"]);
    let hint = l.diagnostics[0].hint.clone().unwrap();
    assert!(hint.contains("top, left, right, bottom"), "{hint}");
    let ok = run("    shape: diamond\n    badge:\n      top: x\n");
    assert!(ok.is_valid(), "{:?}", ok.diagnostics);
}

#[test]
fn cylinders_take_the_four_outline_midpoints_only() {
    for shape in ["cylinder", "cylinder-horizontal", "ellipse"] {
        let l = run(&format!(
            "    shape: {shape}\n    badge:\n      bottom-left: x\n"
        ));
        assert_eq!(codes(&l), vec!["schema.unsupported_position"], "{shape}");
        let ok = run(&format!("    shape: {shape}\n    badge:\n      right: x\n"));
        assert!(ok.is_valid(), "{shape}: {:?}", ok.diagnostics);
    }
}

#[test]
fn style_accepts_only_the_properties_of_a_badge() {
    let l = run(
        "    badge:\n      top-right:\n        text: x\n        style:\n          gap: 3\n          fill: \"#ff0000\"\n",
    );
    assert_eq!(codes(&l), vec!["schema.unsupported_property"]);
    assert!(l.diagnostics[0].hint.clone().unwrap().contains("fill"));
}

#[test]
fn a_mapping_without_text_or_with_unknown_keys_is_reported() {
    let l = run("    badge:\n      top-right:\n        class:\n          - rose\n");
    assert_eq!(codes(&l), vec!["schema.missing_property"]);
    let l = run("    badge:\n      top-right:\n        text: x\n        bogus: red\n");
    assert_eq!(codes(&l), vec!["schema.unknown_property"]);
}

#[test]
fn badge_is_only_for_boxes() {
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: text\n    text: x\n    badge: \"3\"\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert_eq!(codes(&l), vec!["schema.unknown_property"]);
}

#[test]
fn every_problem_is_reported_in_one_pass() {
    let l = run("    badge:\n      center: x\n      start: y\n      top: \"\"\n");
    assert_eq!(l.diagnostics.len(), 3, "{:?}", l.diagnostics);
}

#[test]
fn a_badge_on_slot_content_is_rejected_with_a_hint() {
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  c:\n    type: container\n    kind: panel\n    size: [300, 160]\n    slots:\n      title:\n        type: box\n        text: Hi\n        badge: \"3\"\n";
    let l = load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new());
    assert!(!l.is_valid());
    let d = l
        .diagnostics
        .iter()
        .find(|d| d.code == "schema.unknown_property")
        .unwrap_or_else(|| panic!("{:?}", l.diagnostics));
    let hint = d.hint.clone().unwrap_or_default();
    assert!(hint.contains("no id"), "{hint}");
}
