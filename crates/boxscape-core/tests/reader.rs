//! Reading documents into the model: shapes, errors, and one-pass reporting (FR-038, SC-006).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::diag::{Diagnostic, Severity};
use boxscape_core::limits::Limits;
use boxscape_core::model::{Body, Shape};
use boxscape_core::resolver::InMemoryResolver;
use boxscape_core::{Loaded, load};

fn run(src: &str) -> Loaded {
    load(src.as_bytes(), &Limits::default(), &InMemoryResolver::new())
}

fn codes(l: &Loaded) -> Vec<&str> {
    l.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

fn find<'a>(l: &'a Loaded, code: &str) -> &'a Diagnostic {
    l.diagnostics
        .iter()
        .find(|d| d.code == code)
        .unwrap_or_else(|| panic!("no {code} in {:?}", l.diagnostics))
}

const OK: &str = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    text: A\n";

#[test]
fn minimal_document_loads() {
    let l = run(OK);
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let d = l.diagram.unwrap();
    assert_eq!(d.title.as_deref(), Some("T"));
    let a = d.elements.values().next().unwrap();
    assert!(
        matches!(&a.body, Body::Box { shape: Shape::Rectangle, text: Some(t), .. } if t.only_plain(boxscape_core::model::Position::Center) == Some("A"))
    );
}

#[test]
fn unknown_property_has_a_hint_and_location() {
    let l = run("boxscape: \"0.1\"\ntitle: T\nelemets: {}\n");
    let d = find(&l, "schema.unknown_property");
    assert_eq!(d.hint.as_deref(), Some("Did you mean 'elements'?"));
    assert_eq!(d.line(), Some(3));
}

#[test]
fn wrong_types_and_enums_are_reported_with_paths() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    shape: squarcle\n    at: 5\n    order: x\n",
    );
    assert_eq!(
        codes(&l),
        ["schema.bad_enum", "schema.wrong_type", "schema.wrong_type"]
    );
    assert_eq!(
        find(&l, "schema.bad_enum").location.as_ref().unwrap().path,
        "elements.a.shape"
    );
    assert!(
        find(&l, "schema.bad_enum")
            .hint
            .as_deref()
            .unwrap()
            .starts_with("Valid values:")
    );
    let near =
        run("boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    shape: rouned\n");
    assert_eq!(
        find(&near, "schema.bad_enum").hint.as_deref(),
        Some("Did you mean 'rounded'?")
    );
}

#[test]
fn missing_properties_are_reported() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a: {}\n  b:\n    type: text\nconnectors:\n  c:\n    from: a\n",
    );
    let mut got = codes(&l);
    got.sort_unstable();
    assert_eq!(
        got,
        [
            "schema.missing_property",
            "schema.missing_property",
            "schema.missing_property"
        ]
    );
}

#[test]
fn later_feature_types_are_rejected_with_a_planned_hint() {
    let l = run("boxscape: \"0.1\"\ntitle: T\nelements:\n  t:\n    type: marker\n");
    let d = find(&l, "schema.bad_enum");
    assert!(d.hint.as_deref().unwrap().contains("callouts"), "{d:?}");
}

#[test]
fn bad_ids_are_reported_and_other_elements_still_read() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  1bad:\n    type: box\n  ok:\n    type: box\n",
    );
    assert_eq!(codes(&l), ["id.invalid"]);
    assert!(
        l.diagram
            .unwrap()
            .elements
            .keys()
            .any(|k| k.as_str() == "ok")
    );
}

#[test]
fn value_form_errors_are_located() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    at: [\"web.right+16\", 0]\n    size: [fit, \"12px\"]\n",
    );
    assert_eq!(codes(&l), ["value.bad_form", "value.bad_form"]);
    assert_eq!(l.diagnostics[0].line(), Some(6));
    assert_eq!(l.diagnostics[1].line(), Some(7));
}

#[test]
fn all_problems_in_one_pass_without_derived_noise() {
    // An anchor poisons one value; it must not also produce a "wrong type" for the same spot.
    let l = run(
        "boxscape: \"0.1\"\ntitle: &t Hello\nelements:\n  a:\n    type: box\n    zed: 1\n    shape: nope\n",
    );
    assert_eq!(
        codes(&l),
        ["yaml.anchor", "schema.unknown_property", "schema.bad_enum"]
    );
}

#[test]
fn header_problems_stop_interpretation() {
    assert_eq!(codes(&run("title: T\n")), ["version.missing"]);
    let l = run("boxscape: \"1.0\"\ntitle: T\nbogus: 1\n");
    assert_eq!(codes(&l), ["version.unsupported"]);
    assert!(l.diagram.is_none());
    assert_eq!(codes(&run("boxscape: nonsense\n")), ["version.unsupported"]);
    assert_eq!(codes(&run("")), ["version.missing"]);
    assert_eq!(codes(&run("- a\n- b\n")), ["schema.wrong_type"]);
}

#[test]
fn newer_minor_downgrades_unknown_properties_to_warnings() {
    let l = run("boxscape: \"0.9\"\ntitle: T\nfuture: 1\n");
    assert_eq!(codes(&l), ["version.unknown_property"]);
    assert!(l.is_valid());
}

#[test]
fn elements_limit_is_enforced() {
    let limits = Limits {
        elements: 2,
        ..Limits::default()
    };
    let src = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n  b:\n    type: box\n  c:\n    type: box\n";
    let l = load(src.as_bytes(), &limits, &InMemoryResolver::new());
    assert!(codes(&l).contains(&"limit.elements"));
    assert!(l.diagnostics.iter().any(|d| d.severity == Severity::Error));
}

#[test]
fn bad_class_names_and_sizes_are_flagged() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    class: [ok, \"9no\"]\n    size: [-1, 5]\n    min-size: [10, 0]\n    max-size: [5, 0]\n",
    );
    let mut got = codes(&l);
    got.retain(|c| *c != "ref.unknown_class");
    got.sort_unstable();
    assert_eq!(
        got,
        ["schema.bad_value", "schema.bad_value", "schema.bad_value"]
    );
}

// ---- max-width (feature 002, G-011a, G-084) ----

#[test]
fn max_width_is_accepted_on_text_and_box_and_canonicalized_after_max_size() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n    text: A\n    max-width: 120\n    max-size: [200, 50]\n  t:\n    type: text\n    text: T\n    max-width: 80.5\n",
    );
    assert!(l.is_valid(), "{:?}", l.diagnostics);
    let c = boxscape_core::canon::canonicalize(&l).unwrap();
    let a = c.find("max-size").unwrap();
    let b = c.find("max-width: 120").unwrap();
    assert!(a < b, "{c}");
    assert!(c.contains("max-width: 80.5"), "{c}");
    // parse -> serialize -> parse is stable
    let again = run(&c);
    assert_eq!(boxscape_core::canon::canonicalize(&again).unwrap(), c);
}

#[test]
fn max_width_must_be_positive() {
    for bad in ["0", "-5"] {
        let l = run(&format!(
            "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: text\n    text: A\n    max-width: {bad}\n"
        ));
        let d = find(&l, "schema.bad_value");
        assert!(d.message.contains("max-width"), "{d:?}");
        assert_eq!(d.line(), Some(7), "{d:?}");
    }
}

#[test]
fn max_width_is_rejected_on_containers_and_unknown_tokens_are_reported() {
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  c:\n    type: container\n    max-width: 10\n",
    );
    find(&l, "schema.unknown_property");
    let l = run(
        "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: text\n    text: A\n    max-width: $nope\n",
    );
    find(&l, "ref.unknown_token");
}
