//! Selector grammar and the style property vocabulary (contracts/theme-rules.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::diag::Diagnostic;
use boxscape_core::model::Scalar;
use boxscape_core::theme::selector::{Selector, Subject};
use boxscape_core::theme::style::{check_property, check_unsafe};
use boxscape_core::value::Num;

fn num(n: i64) -> Scalar {
    Scalar::Number(Num::from_thousandths(n * 1000))
}

fn text(s: &str) -> Scalar {
    Scalar::Text(s.to_string())
}

fn code(r: Result<(), Diagnostic>) -> String {
    r.expect_err("expected an error").code
}

#[test]
fn accepted_selectors() {
    for s in [
        "box",
        "text.title",
        ".warning",
        "container.card",
        "container.card > text.title",
        "container text",
        "container.card::header",
        ".card::footer > text",
        "connector.async",
        "box.a.b.c",
        "topic.depth-2",
    ] {
        Selector::parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"));
    }
}

#[test]
fn excluded_constructs_are_rejected() {
    for s in [
        "",
        " ",
        "*",
        "box[kind=a]",
        "box:hover",
        "box:not(.a)",
        "box + box",
        "box ~ box",
        "box !important",
        "box#id",
        "#id",
        "calc(1)",
        "var(--x)",
        "::title",
        "box::",
        "box::nope",
        "foo",
        "box >",
        "> box",
        "box > > text",
        "box..a",
        "box.",
        ".",
        "box::title::header",
        "box.a:b",
    ] {
        let e = Selector::parse(s).expect_err(s);
        assert_eq!(e.code, "theme.bad_selector", "{s}");
    }
}

#[test]
fn unknown_type_gets_a_hint() {
    let e = Selector::parse("bxo").unwrap_err();
    assert_eq!(e.hint.as_deref(), Some("Did you mean 'box'?"));
}

#[test]
fn specificity_orders_by_classes_then_types_then_slots_then_combinators() {
    let sp = |s: &str| Selector::parse(s).unwrap().specificity();
    assert!(sp(".a") > sp("box"));
    assert!(sp(".a.b") > sp(".a"));
    assert!(sp("box.a") > sp(".a"));
    assert!(sp("container text") > sp("text"));
    assert!(sp("container > text") == sp("container text"));
    assert!(sp("container.card::header") > sp("container.card"));
    assert!(sp(".a") > sp("container box text"));
}

#[test]
fn matching_follows_type_class_slot_and_ancestors() {
    let box_a = Subject::new("box", &["a", "depth-1"]);
    let card = Subject::new("container", &["card", "kind-card", "depth-0"]);
    let group = Subject::new("container", &["group"]);
    let m = |sel: &str, s: &Subject, anc: &[Subject]| Selector::parse(sel).unwrap().matches(s, anc);
    assert!(m("box", &box_a, &[]));
    assert!(m(".a", &box_a, &[]));
    assert!(m("box.a.depth-1", &box_a, &[]));
    assert!(!m("text", &box_a, &[]));
    assert!(!m("box.b", &box_a, &[]));
    assert!(m("container.card box", &box_a, std::slice::from_ref(&card)));
    assert!(m(
        "container.card > box",
        &box_a,
        std::slice::from_ref(&card)
    ));
    assert!(m("container box", &box_a, &[card.clone(), group.clone()]));
    assert!(m(
        "container.card box",
        &box_a,
        &[card.clone(), group.clone()]
    ));
    assert!(!m(
        "container.card > box",
        &box_a,
        &[card.clone(), group.clone()]
    ));
    assert!(!m("container.card box", &box_a, &[]));
    // Slots: `::header` matches only the slot subject, and a plain compound never matches a slot subject.
    let header = Subject::new("container", &["card"]).with_slot("header");
    assert!(m("container.card::header", &header, &[]));
    assert!(!m("container.card::footer", &header, &[]));
    assert!(!m("container.card", &header, &[]));
    assert!(!m("container.card::header", &card, &[]));
}

#[test]
fn vocabulary_accepts_valid_values() {
    let ok: Vec<(&str, Scalar)> = vec![
        ("fill", text("#fff")),
        ("fill", text("#FFAA00")),
        ("fill", text("#11223344")),
        ("fill", text("none")),
        ("fill", text("transparent")),
        ("fill", text("$colour.fill.grey")),
        ("stroke", text("#000")),
        ("stroke.width", num(2)),
        ("stroke.width", text("$stroke.hairline")),
        ("stroke.style", text("dashed")),
        ("radius", num(0)),
        ("opacity", Scalar::Number(Num::from_thousandths(500))),
        ("font.family", text("Inter, sans-serif")),
        ("font.size", num(14)),
        ("font.weight", num(700)),
        ("font.weight", text("bold")),
        ("text.colour", text("#123")),
        ("text.align", text("centre")),
        ("text.valign", text("middle")),
        ("line.height", Scalar::Number(Num::from_thousandths(1500))),
        ("padding", num(8)),
        (
            "padding",
            Scalar::List(vec![num(1), num(2), num(3), num(4)]),
        ),
        (
            "margin",
            Scalar::List(vec![num(1), text("$space.2"), num(3), num(4)]),
        ),
        ("gap", num(8)),
        ("align", text("start")),
        ("justify", text("space-between")),
        ("marker.size", num(8)),
        ("jump.shape", text("arc")),
        ("jump.size", num(6)),
        ("route.stub", num(24)),
        ("route.stub", text("$space.4")),
    ];
    for (name, v) in ok {
        check_property(name, &v).unwrap_or_else(|e| panic!("{name} = {v:?}: {e:?}"));
    }
}

#[test]
fn route_stub_must_be_a_positive_length() {
    assert_eq!(
        code(check_property("route.stub", &num(0))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("route.stub", &text("long"))),
        "schema.wrong_type"
    );
}

#[test]
fn vocabulary_rejects_wrong_types_and_unknown_names() {
    assert_eq!(
        code(check_property("fill", &text("red"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("fill", &text("#ff"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("fill", &text("rgb(0,0,0)"))),
        "schema.wrong_type"
    );
    assert_eq!(code(check_property("fill", &num(1))), "schema.wrong_type");
    assert_eq!(
        code(check_property("stroke.width", &num(-1))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("stroke.style", &text("wavy"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("opacity", &num(2))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("font.size", &num(0))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("font.weight", &num(50))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("font.weight", &text("heavy"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("text.align", &text("left"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property(
            "padding",
            &Scalar::List(vec![num(1), num(2)])
        )),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("jump.shape", &text("zigzag"))),
        "schema.wrong_type"
    );
    assert_eq!(
        code(check_property("fil", &text("#fff"))),
        "schema.unknown_property"
    );
    let e = check_property("fil", &text("#fff")).unwrap_err();
    assert_eq!(e.hint.as_deref(), Some("Did you mean 'fill'?"));
}

#[test]
fn unsafe_values_are_flagged() {
    for bad in [
        "url(http://x/y.png)",
        "URL(x)",
        "expression(alert(1))",
        "javascript:alert(1)",
        "data:text/html,x",
        "@import 'x'",
        "https://evil",
        "file:///etc/passwd",
    ] {
        let d = check_unsafe(&text(bad)).unwrap_or_else(|| panic!("{bad}"));
        assert_eq!(d.code, "theme.unsafe_value", "{bad}");
    }
    assert!(check_unsafe(&text("Inter, sans-serif")).is_none());
    assert!(check_unsafe(&Scalar::List(vec![text("javascript:1")])).is_some());
}

#[test]
fn route_radius_is_a_non_negative_length() {
    for ok in [num(0), num(10), text("$radius.connector")] {
        check_property("route.radius", &ok).unwrap_or_else(|e| panic!("{ok:?}: {e:?}"));
    }
    for bad in [num(-1), text("x"), text("$colour.line")] {
        assert_eq!(
            code(check_property("route.radius", &bad)),
            "schema.wrong_type"
        );
    }
}
