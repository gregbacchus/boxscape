//! Emitter quoting and layout (contracts/yaml-subset.md, canonical form 1 to 6).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::yaml::{Entry, Node, emit};

fn map(entries: Vec<(&str, Node)>) -> Node {
    Node::map(entries.into_iter().map(|(k, v)| Entry::new(k, v)).collect())
}

#[test]
fn ambiguous_strings_are_always_double_quoted() {
    for s in [
        "yes", "no", "on", "off", "null", "~", "1e3", "0777", "0x1F", ".5", "true", "False", "12",
        "-1", "+1", "1.5", "", " lead", "trail ", "- dash", "? q", ": c", "#hash", "a: b", "a #b",
        "end:", "@at", "`tick", "%pct", "&a", "*a", "!t", "|b", ">f", "[x", "{x", "'q", "\"q",
    ] {
        let out = emit(&map(vec![("k", Node::string(s))]));
        assert!(out.starts_with("k: \""), "{s:?} emitted as {out:?}");
    }
}

#[test]
fn safe_strings_stay_plain() {
    for s in ["hello", "Web server", "a-b_c", "x.y", "100% sure", "a:b"] {
        let out = emit(&map(vec![("k", Node::string(s))]));
        assert_eq!(out, format!("k: {s}\n"), "{s:?}");
    }
}

#[test]
fn raw_scalars_are_verbatim() {
    let out = emit(&map(vec![
        ("n", Node::raw("12.5")),
        ("b", Node::raw("true")),
    ]));
    assert_eq!(out, "n: 12.5\nb: true\n");
}

#[test]
fn escapes_in_double_quotes() {
    let out = emit(&map(vec![("k", Node::string("a\"b\\c\td\u{1}"))]));
    assert_eq!(out, "k: \"a\\\"b\\\\c\\td\\u0001\"\n");
}

#[test]
fn newlines_use_literal_blocks() {
    let out = emit(&map(vec![
        ("k", Node::string("one\ntwo\n")),
        ("j", Node::string("a\nb")),
    ]));
    assert_eq!(out, "k: |\n  one\n  two\nj: |-\n  a\n  b\n");
}

#[test]
fn no_line_wrapping() {
    let long = "word ".repeat(100);
    let long = long.trim();
    let out = emit(&map(vec![("k", Node::string(long))]));
    assert_eq!(out, format!("k: {long}\n"));
}

#[test]
fn indentation_flow_pairs_and_blank_lines_between_sections() {
    let doc = map(vec![
        ("boxscape", Node::string("0.1")),
        ("title", Node::string("T")),
        (
            "elements",
            map(vec![(
                "a",
                map(vec![
                    ("at", Node::flow(vec![Node::raw("1"), Node::raw("2")])),
                    ("class", Node::seq(vec![Node::string("x")])),
                ]),
            )]),
        ),
        ("connectors", map(vec![])),
    ]);
    let want = "boxscape: \"0.1\"\ntitle: T\n\nelements:\n  a:\n    at: [1, 2]\n    class:\n      - x\n\nconnectors: {}\n";
    assert_eq!(emit(&doc), want);
}

#[test]
fn sequences_of_maps_align_under_the_dash() {
    let doc = map(vec![(
        "rules",
        Node::seq(vec![map(vec![
            ("select", Node::string("box")),
            ("fill", Node::string("#fff")),
        ])]),
    )]);
    assert_eq!(emit(&doc), "rules:\n  - select: box\n    fill: \"#fff\"\n");
}

#[test]
fn comments_are_reemitted_under_their_node() {
    let mut v = Node::raw("1");
    v.trailing = Some(" why".into());
    v.leading = vec![" about a".into()];
    let out = emit(&map(vec![("a", v)]));
    assert_eq!(out, "# about a\na: 1 # why\n");
}

#[test]
fn ends_with_exactly_one_newline_and_no_trailing_spaces() {
    let out = emit(&map(vec![("a", Node::string("x")), ("b", Node::null())]));
    assert!(out.ends_with('\n') && !out.ends_with("\n\n"));
    assert!(out.lines().all(|l| l == l.trim_end()));
}
