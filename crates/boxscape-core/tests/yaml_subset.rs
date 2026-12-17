//! Accept/reject table for the restricted YAML subset (contracts/yaml-subset.md).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use boxscape_core::limits::Limits;
use boxscape_core::yaml::{Kind, Node, parse};

fn codes(src: &str) -> Vec<String> {
    parse(src.as_bytes(), &Limits::default())
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

fn ok(src: &str) -> Node {
    let p = parse(src.as_bytes(), &Limits::default());
    assert!(
        p.diagnostics.is_empty(),
        "unexpected diagnostics for {src:?}: {:?}",
        p.diagnostics
    );
    p.node
}

#[test]
fn rejected_constructs_have_their_codes() {
    let table: &[(&str, &str)] = &[
        ("a:\n\tb: 1\n", "syntax.tab"),
        ("a: &x 1\n", "yaml.anchor"),
        ("a: *x\n", "yaml.alias"),
        ("<<: 1\n", "yaml.merge"),
        ("a: !tag 1\n", "yaml.tag"),
        ("a: !!str 1\n", "yaml.tag"),
        ("a: {x: 1}\n", "yaml.flow"),
        ("a: [[1, 2], 3]\n", "yaml.flow"),
        ("a: [1]\n", "yaml.flow"),
        ("a: [1, 2, 3, 4, 5]\n", "yaml.flow"),
        ("a: 1\n---\nb: 2\n", "yaml.multidoc"),
        ("%YAML 1.2\n---\na: 1\n", "yaml.directive"),
        ("a: 1\na: 2\n", "yaml.duplicate_key"),
        ("? a\n: 1\n", "yaml.complex_key"),
        // A question mark followed by a tab is a complex key too, not a plain scalar (found by the
        // emit/parse round-trip fuzz).
        ("?\t", "yaml.complex_key"),
        ("a: >\n  text\n", "yaml.folded"),
        ("a: \"abc\n", "syntax.unterminated_string"),
        ("a: \"bad \\q escape\"\n", "syntax.bad_escape"),
    ];
    for (src, want) in table {
        let got = codes(src);
        assert!(
            got.iter().any(|c| c == want),
            "{src:?}: wanted {want}, got {got:?}"
        );
    }
}

#[test]
fn invalid_utf8_is_syntax_encoding() {
    let p = parse(&[b'a', b':', b' ', 0xFF, b'\n'], &Limits::default());
    assert!(p.diagnostics.iter().any(|d| d.code == "syntax.encoding"));
}

#[test]
fn bom_and_crlf_are_warnings_not_errors() {
    let p = parse(b"\xEF\xBB\xBFa: 1\r\nb: 2\r\n", &Limits::default());
    let codes: Vec<_> = p.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert!(codes.contains(&"syntax.bom"), "{codes:?}");
    assert!(codes.contains(&"syntax.crlf"), "{codes:?}");
    assert!(
        p.diagnostics
            .iter()
            .all(|d| d.severity == boxscape_core::diag::Severity::Warning)
    );
    assert!(matches!(p.node.kind, Kind::Map(ref m) if m.len() == 2));
}

#[test]
fn diagnostics_are_located() {
    let p = parse(b"a: 1\nb: &x 2\n", &Limits::default());
    let d = &p.diagnostics[0];
    let loc = d.location.as_ref().expect("location");
    assert_eq!(loc.line, Some(2));
    assert_eq!(loc.column, Some(4));
}

#[test]
fn all_problems_reported_in_one_pass() {
    let got = codes("a: &x 1\nb: *y\nc: !t 3\n");
    assert_eq!(got, ["yaml.anchor", "yaml.alias", "yaml.tag"]);
}

#[test]
fn accepts_the_documented_subset() {
    ok("---\na: 1\nb:\n  - x\n  - y: 2\n    z: 3\n");
    ok("a: 'single ''quoted'''\nb: \"double \\\"q\\\" \\u00e9\"\n");
    ok("t: |\n  line one\n  line two\n");
    ok("a: []\nb: {}\n");
    ok("at: [120, 40]\nsize: [\"50%\", fit]\nmargin: [1, 2, 3, 4]\n");
    ok("# lead\na: 1 # trail\n");
    ok("list:\n- a\n- b\n");
}

#[test]
fn scalars_are_never_typed() {
    let n = ok("a: yes\nb: 12\nc: null\n");
    let Kind::Map(entries) = &n.kind else {
        panic!("map")
    };
    for (e, want) in entries.iter().zip(["yes", "12", "null"]) {
        let Kind::Scalar { value, .. } = &e.value.kind else {
            panic!("scalar")
        };
        assert_eq!(value, want);
    }
}

#[test]
fn flow_pair_is_a_short_flow_sequence() {
    let n = ok("at: [120, 40]\n");
    let Kind::Map(entries) = &n.kind else {
        panic!("map")
    };
    assert!(matches!(&entries[0].value.kind, Kind::Seq { items, flow: true } if items.len() == 2));
}

#[test]
fn literal_block_keeps_line_breaks() {
    let n = ok("t: |\n  one\n  two\n");
    let Kind::Map(entries) = &n.kind else {
        panic!("map")
    };
    assert!(matches!(&entries[0].value.kind, Kind::Scalar { value, .. } if value == "one\ntwo\n"));
}

#[test]
fn oversize_input_is_a_limit_error_not_a_panic() {
    let limits = Limits {
        size_bytes: 16,
        ..Limits::default()
    };
    let p = parse(&[b'a'; 100], &limits);
    assert_eq!(p.diagnostics[0].code, "limit.size");
}

#[test]
fn deep_nesting_is_a_limit_error() {
    let mut s = String::new();
    for i in 0..40 {
        s.push_str(&"  ".repeat(i));
        s.push_str("k:\n");
    }
    s.push_str(&"  ".repeat(40));
    s.push_str("v: 1\n");
    let got = codes(&s);
    assert!(got.contains(&"limit.depth".to_string()), "{got:?}");
}
