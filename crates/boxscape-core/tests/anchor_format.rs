//! The element `anchor` property in the file format (feature 005, FR-001, FR-002, FR-019, FR-021,
//! FR-039; contracts/element-anchor.md A1, A6): reading, validation, canonical form.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::canon::canonical_text;
use boxscape_core::limits::Limits;
use boxscape_core::model::element::Place;
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(body: &str) -> Loaded {
    let doc = format!("boxscape: \"0.1\"\ntitle: T\n{body}");
    load(doc.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<(String, String)> {
    l.diagnostics
        .iter()
        .map(|d| (d.code.clone(), d.hint.clone().unwrap_or_default()))
        .collect()
}

#[test]
fn all_nine_combinations_are_read() {
    for h in ["start", "center", "end"] {
        for v in ["start", "center", "end"] {
            let l = run(&format!(
                "elements:\n  a:\n    type: box\n    at: [0, 0]\n    anchor: [{h}, {v}]\n"
            ));
            assert!(l.is_valid(), "{h} {v}: {:?}", l.diagnostics);
            let a =
                l.diagram.unwrap().elements[&boxscape_core::model::Id::parse("a").unwrap()].anchor;
            let want = |s: &str| match s {
                "start" => Place::Start,
                "center" => Place::Center,
                _ => Place::End,
            };
            assert_eq!(a, Some([want(h), want(v)]));
        }
    }
}

#[test]
fn anchor_is_accepted_on_text_and_containers() {
    let l = run(
        "elements:\n  t:\n    type: text\n    text: hi\n    anchor: [end, start]\n  c:\n    type: container\n    anchor: [start, end]\n",
    );
    assert!(l.is_valid(), "{:?}", l.diagnostics);
}

#[test]
fn a_wrong_shape_is_a_wrong_type_error_showing_the_form() {
    for bad in [
        " center",
        "\n      - center",
        "\n      - center\n      - center\n      - center",
        "\n      h: center",
    ] {
        let l = run(&format!(
            "elements:\n  a:\n    type: box\n    anchor:{bad}\n"
        ));
        let c = codes(&l);
        assert!(
            c.iter().any(|(code, _)| code == "schema.wrong_type"),
            "{bad}: {c:?}"
        );
    }
}

#[test]
fn an_unknown_value_lists_the_valid_values() {
    let l = run(
        "elements:\n  a:\n    type: box\n    anchor: [middle, top]\n  b:\n    type: box\n    anchor: [left, center]\n",
    );
    let c = codes(&l);
    let bad: Vec<_> = c
        .iter()
        .filter(|(code, _)| code == "schema.bad_enum")
        .collect();
    assert_eq!(bad.len(), 3, "middle, top and left: {c:?}");
    for (_, hint) in &bad {
        assert!(
            hint.contains("start, center, end"),
            "hint lists the values: {hint}"
        );
    }
    // The words a reader is likely to try are mapped.
    assert!(
        bad.iter().any(|(_, h)| h.contains("'left' is 'start'")),
        "{bad:?}"
    );
    assert!(
        bad.iter().any(|(_, h)| h.contains("'top' is 'start'")),
        "{bad:?}"
    );
    assert!(
        bad.iter().any(|(_, h)| h.contains("'middle' is 'center'")),
        "{bad:?}"
    );
}

#[test]
fn a_slot_element_and_a_connector_have_no_anchor() {
    let l = run(
        "elements:\n  c:\n    type: container\n    slots:\n      title:\n        type: text\n        text: T\n        anchor: [start, start]\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n  k:\n    from: a\n    to: b\n    anchor: [start, start]\n",
    );
    let c = codes(&l);
    let unknown: Vec<_> = c
        .iter()
        .filter(|(code, _)| code == "schema.unknown_property")
        .collect();
    assert_eq!(unknown.len(), 2, "{c:?}");
}

#[test]
fn every_problem_is_reported_in_one_pass() {
    let l = run(
        "elements:\n  a:\n    type: box\n    anchor: [x, y]\n    size: [-1, 1]\n  b:\n    type: box\n    anchor: nope\n",
    );
    let n = l.diagnostics.len();
    assert!(n >= 4, "{:?}", l.diagnostics);
}

#[test]
fn canonical_form_puts_anchor_right_after_at_and_keeps_a_written_default() {
    let l = run(
        "elements:\n  a:\n    type: box\n    size: [100, 20]\n    anchor: [center, center]\n    at: [5, 6]\n",
    );
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let text = canonical_text(l.diagram.as_ref().unwrap());
    let at = text.find("    at: [5, 6]").unwrap();
    let anchor = text.find("    anchor: [center, center]").unwrap();
    let size = text.find("    size: [100, 20]").unwrap();
    assert!(at < anchor && anchor < size, "{text}");
    // An element that does not write an anchor gets none.
    let l = run("elements:\n  a:\n    type: box\n    at: [1, 1]\n");
    assert!(!canonical_text(l.diagram.as_ref().unwrap()).contains("anchor"));
}

#[test]
fn round_trip_is_lossless() {
    let l = run("elements:\n  a:\n    type: box\n    at: [5, 6]\n    anchor: [end, start]\n");
    let text = canonical_text(l.diagram.as_ref().unwrap());
    let again = run(text.trim_start_matches("boxscape: \"0.1\"\ntitle: T\n"));
    // Same model after a parse of the canonical text.
    let l2 = load(
        text.as_bytes(),
        &Limits::default(),
        &InMemoryResolver::new(),
    );
    assert_eq!(l.diagram, l2.diagram);
    drop(again);
}
