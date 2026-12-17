//! The error catalogue in `contracts/errors.md` matches `diag::code::ALL`, and every code owned by
//! this feature is actually triggered (INV-C2, INV-Q4).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use boxscape_core::diag::{Severity, code};
use boxscape_core::limits::Limits;
use boxscape_core::load;
use boxscape_core::resolver::InMemoryResolver;

/// Codes reserved for later features (002 to 005); the format reserves them now so they are never reused.
const NOT_YET: &[&str] = &[
    "ref.unknown_icon",
    "value.unresolvable",
    "value.axis",
    "anchor.empty_slot",
    "anchor.name_collision",
    "layout.cycle",
    "layout.overflow",
    "layout.text_overflow",
    "layout.callout_no_space",
    "route.overlap",
    "route.crosses_element",
    "erd.duplicate_column",
    "erd.unknown_column",
    "erd.bad_cardinality",
    "marker.duplicate",
    "marker.unmatched",
    "svg.unsafe",
    "svg.no_bounds",
    "svg.too_large",
    "limit.svg",
];

fn catalogue() -> BTreeMap<String, Severity> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../specs/001-diagram-file-format/contracts/errors.md");
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = BTreeMap::new();
    let mut in_table = false;
    for line in text.lines() {
        if line.starts_with("| Group") {
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        if !line.starts_with('|') {
            break;
        }
        let cells: Vec<&str> = line.split('|').collect();
        let Some(codes) = cells.get(2) else { continue };
        let mut rest = *codes;
        while let Some(a) = rest.find('`') {
            let Some(b) = rest[a + 1..].find('`') else {
                break;
            };
            let name = &rest[a + 1..a + 1 + b];
            let after = &rest[a + 2 + b..];
            let warn = after.trim_start().starts_with("(w)");
            out.insert(
                name.to_string(),
                if warn {
                    Severity::Warning
                } else {
                    Severity::Error
                },
            );
            rest = after;
        }
    }
    out
}

#[test]
fn the_catalogue_and_the_code_table_agree() {
    let doc = catalogue();
    let src: BTreeMap<String, Severity> = code::ALL
        .iter()
        .map(|(c, s)| ((*c).to_string(), *s))
        .collect();
    assert_eq!(src.len(), code::ALL.len(), "duplicate codes in code::ALL");
    let only_doc: Vec<_> = doc.keys().filter(|k| !src.contains_key(*k)).collect();
    let only_src: Vec<_> = src.keys().filter(|k| !doc.contains_key(*k)).collect();
    assert!(
        only_doc.is_empty(),
        "documented but not in code::ALL: {only_doc:?}"
    );
    assert!(
        only_src.is_empty(),
        "in code::ALL but undocumented: {only_src:?}"
    );
    for (c, s) in &doc {
        assert_eq!(src.get(c), Some(s), "severity of {c}");
    }
}

#[test]
fn codes_follow_the_group_dot_name_shape() {
    for (c, _) in code::ALL {
        let (g, n) = c.split_once('.').unwrap();
        assert!(!g.is_empty() && !n.is_empty(), "{c}");
        assert!(
            c.chars()
                .all(|ch| ch.is_ascii_lowercase() || ch == '.' || ch == '_'),
            "{c}"
        );
    }
}

#[test]
fn the_not_yet_list_names_only_real_codes() {
    let all: BTreeSet<&str> = code::ALL.iter().map(|(c, _)| *c).collect();
    for c in NOT_YET {
        assert!(all.contains(c), "{c} is not a code");
    }
}

/// Every conformance fixture's expected diagnostics, plus the inline documents in
/// `tests/support/triggers.rs`, must between them raise every code this feature owns.
#[test]
fn every_owned_code_is_triggered_somewhere() {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (_, doc, lim, res) in triggers() {
        let l = load(&doc, &lim, &res);
        seen.extend(l.diagnostics.iter().map(|d| d.code.clone()));
    }
    let missing: Vec<&str> = code::ALL
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| !NOT_YET.contains(c) && !seen.contains(*c))
        .collect();
    assert!(
        missing.is_empty(),
        "owned codes never triggered: {missing:?}"
    );
}

#[test]
fn every_trigger_raises_the_code_it_claims() {
    for (want, doc, lim, res) in triggers() {
        let l = load(&doc, &lim, &res);
        assert!(
            l.diagnostics.iter().any(|d| d.code == want),
            "{want} not raised by:\n{}",
            String::from_utf8_lossy(&doc)
        );
    }
}

fn triggers() -> Vec<Trig> {
    let mut v: Vec<Trig> = Vec::new();
    // Conformance fixtures: pair each expected code with its input.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/conformance");
    let mut dirs: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        let input = std::fs::read_to_string(d.join("input.boxscape.yaml")).unwrap();
        let exp = std::fs::read_to_string(d.join("diagnostics.json")).unwrap_or_default();
        for (c, _) in code::ALL {
            if exp.contains(&format!("\"code\": \"{c}\"")) {
                v.push((
                    c,
                    input.clone().into_bytes(),
                    Limits::default(),
                    InMemoryResolver::new(),
                ));
            }
        }
    }
    v.extend(inline());
    v.extend(limit_triggers());
    v
}

type Trig = (&'static str, Vec<u8>, Limits, InMemoryResolver);

fn plain(c: &'static str, doc: String) -> Trig {
    (
        c,
        doc.into_bytes(),
        Limits::default(),
        InMemoryResolver::new(),
    )
}

fn limit_triggers() -> Vec<Trig> {
    let l = Limits::default;
    let mut elements = format!("{H}elements:\n");
    for i in 0..6 {
        elements.push_str(&format!("  e{i}:\n    type: box\n"));
    }
    let mut refs = format!("{H}elements:\n  e0:\n    type: box\n    at: [0, 0]\n");
    for i in 1..8 {
        refs.push_str(&format!(
            "  e{i}:\n    type: box\n    at: [\"e{}.right\", 0]\n",
            i - 1
        ));
    }
    let mut conns =
        format!("{H}elements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n");
    for i in 0..3 {
        conns.push_str(&format!("  c{i}:\n    from: a\n    to: b\n"));
    }
    let mut via = format!(
        "{H}elements:\n  a:\n    type: box\n  b:\n    type: box\nconnectors:\n  c:\n    from: a\n    to: b\n    route:\n      via:\n"
    );
    for i in 0..4 {
        via.push_str(&format!("        - [{i}, {i}]\n"));
    }
    let mut rules = format!("{H}styles:\n");
    for i in 0..4 {
        rules.push_str(&format!(
            "  - select: .c{i}\n    set:\n      fill: \"#ffffff\"\n"
        ));
    }
    let mut deep = format!("{H}elements:\n");
    for i in 0..8 {
        deep.push_str(&format!("{}e{i}:\n", "  ".repeat(i + 1)));
    }
    let chain = InMemoryResolver::new()
        .with_theme("./t0.yaml", "theme: t0\nextends:\n  - ./t1.yaml\n")
        .with_theme("./t1.yaml", "theme: t1\nextends:\n  - ./t2.yaml\n")
        .with_theme("./t2.yaml", "theme: t2\n");
    let none = InMemoryResolver::new;
    vec![
        (
            "limit.size",
            format!("{H}{}", "# pad\n".repeat(40)).into_bytes(),
            Limits {
                size_bytes: 64,
                ..l()
            },
            none(),
        ),
        (
            "limit.depth",
            deep.into_bytes(),
            Limits { depth: 4, ..l() },
            none(),
        ),
        (
            "limit.elements",
            elements.clone().into_bytes(),
            Limits { elements: 3, ..l() },
            none(),
        ),
        (
            "limit.connectors",
            conns.into_bytes(),
            Limits {
                connectors: 1,
                ..l()
            },
            none(),
        ),
        (
            "limit.string",
            format!("{H}description: {}\n", "x".repeat(40)).into_bytes(),
            Limits {
                string_bytes: 16,
                ..l()
            },
            none(),
        ),
        (
            "limit.waypoints",
            via.into_bytes(),
            Limits {
                waypoints: 2,
                ..l()
            },
            none(),
        ),
        (
            "limit.rules",
            rules.into_bytes(),
            Limits {
                rules_per_layer: 2,
                ..l()
            },
            none(),
        ),
        (
            "limit.extends_depth",
            format!("{H}theme:\n  - ./t0.yaml\n").into_bytes(),
            Limits {
                extends_depth: 1,
                ..l()
            },
            chain,
        ),
        (
            "limit.ref_depth",
            refs.into_bytes(),
            Limits {
                ref_depth: 3,
                ..l()
            },
            none(),
        ),
        (
            "limit.work",
            elements.into_bytes(),
            Limits { work: 5, ..l() },
            none(),
        ),
        (
            "syntax.encoding",
            b"boxscape: \"0.1\"\ntitle: \xff\xfe\n".to_vec(),
            l(),
            none(),
        ),
        (
            "theme.cycle",
            format!("{H}theme:\n  - ./a.theme.yaml\n").into_bytes(),
            l(),
            InMemoryResolver::new()
                .with_theme("./a.theme.yaml", "theme: a\nextends:\n  - ./b.theme.yaml\n")
                .with_theme("./b.theme.yaml", "theme: b\nextends:\n  - ./a.theme.yaml\n"),
        ),
        (
            "theme.unknown_slot",
            format!("{H}theme:\n  - ./t.theme.yaml\n").into_bytes(),
            l(),
            InMemoryResolver::new().with_theme(
                "./t.theme.yaml",
                "theme: t\ncontainers:\n  card:\n    sidebar:\n      placement: left\n",
            ),
        ),
        plain(
            "theme.no_effect",
            h_doc(
                "elements:\n  g:\n    type: container\n    kind: group\n    styles:\n      - select: box\n        set:\n          fill: \"#ffffff\"\n    children:\n      t:\n        type: text\n        text: hi\n",
            ),
        ),
    ]
}

fn h_doc(rest: &str) -> String {
    format!("{H}{rest}")
}

const H: &str = "boxscape: \"0.1\"\ntitle: T\n";

fn inline() -> Vec<Trig> {
    let h = |rest: &str| format!("{H}{rest}");
    let el = |props: &str| h(&format!("elements:\n  a:\n    type: box\n{props}"));
    let raw: Vec<(&'static str, String)> = vec![
        ("syntax.tab", h("elements:\n\ta:\n")),
        ("syntax.bom", format!("\u{feff}{H}")),
        ("syntax.crlf", H.replace('\n', "\r\n")),
        (
            "syntax.indent",
            h("elements:\n  a:\n     type: box\n    x: 1\n"),
        ),
        ("syntax.unterminated_string", h("description: \"abc\n")),
        ("syntax.bad_escape", h("description: \"a\\qb\"\n")),
        ("yaml.anchor", h("description: &x y\n")),
        ("yaml.alias", h("description: *x\n")),
        ("yaml.merge", h("elements:\n  <<: *x\n")),
        ("yaml.tag", h("description: !!str y\n")),
        ("yaml.flow", h("elements: {a: {type: box}}\n")),
        ("yaml.multidoc", format!("{H}---\nx: 1\n")),
        ("yaml.directive", format!("%YAML 1.2\n---\n{H}")),
        ("yaml.duplicate_key", h("description: a\ndescription: b\n")),
        ("yaml.complex_key", h("? a\n: b\n")),
        ("yaml.folded", h("description: >\n  text\n")),
        ("version.missing", "title: T\n".to_string()),
        ("version.unsupported", "boxscape: \"9.0\"\n".to_string()),
        (
            "version.unknown_property",
            "boxscape: \"0.9\"\ntitle: T\nfuture: 1\n".to_string(),
        ),
        ("id.invalid", h("elements:\n  1bad:\n    type: box\n")),
        ("value.bad_form", el("    at: [\"web.right+16\", 0]\n")),
        ("number.precision", el("    at: [1.2345, 0]\n")),
        ("number.range", el("    at: [999999999999, 0]\n")),
        ("meta.no_title", "boxscape: \"0.1\"\n".to_string()),
        ("meta.bad_source", format!("{H}source: nope\n")),
    ];
    raw.into_iter().map(|(c, d)| plain(c, d)).collect()
}
