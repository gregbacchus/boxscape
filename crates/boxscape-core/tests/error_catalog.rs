//! The error catalog in `contracts/errors.md` matches `diag::code::ALL`, and every code owned by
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
use boxscape_core::error_example::{self, Setup};

/// Codes reserved for later features (002 to 005); the format reserves them now so they are never reused.
const NOT_YET: &[&str] = &[
    "ref.unknown_icon",
    "value.unresolvable",
    "value.axis",
    "anchor.empty_slot",
    "anchor.name_collision",
    "layout.callout_no_space",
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

fn catalog() -> BTreeMap<String, Severity> {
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
fn the_catalog_and_the_code_table_agree() {
    let doc = catalog();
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

/// Every owned code has a documented example under `examples/errors/<code>.invalid.yaml`
/// (with an optional `<code>.setup.json`), and each example actually raises its code.
fn examples() -> Vec<(String, String, Setup)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/errors");
    let mut out = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    paths.sort();
    for p in paths {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let Some(c) = name.strip_suffix(".invalid.yaml") else {
            continue;
        };
        let text = std::fs::read_to_string(&p).unwrap();
        let setup =
            std::fs::read_to_string(dir.join(format!("{c}.setup.json"))).unwrap_or_default();
        out.push((c.to_string(), text, Setup::parse(&setup).unwrap()));
    }
    out
}

#[test]
fn every_example_raises_the_code_it_is_named_for() {
    let mut bad = Vec::new();
    for (c, text, setup) in examples() {
        let l = error_example::run(&text, &setup);
        if !l.diagnostics.iter().any(|d| d.code == c) {
            let got: Vec<_> = l.diagnostics.iter().map(|d| d.code.as_str()).collect();
            bad.push(format!("{c} (got {got:?})"));
        }
    }
    assert!(
        bad.is_empty(),
        "examples that do not raise their code: {bad:#?}"
    );
}

#[test]
fn every_owned_code_has_an_example() {
    let have: BTreeSet<String> = examples().into_iter().map(|(c, _, _)| c).collect();
    // The renderer unit test forces an encoder failure and checks the JSON report fixture.
    let render_report = include_str!("../../../examples/errors/render.png_encode.report.json");
    let render_report: serde_json::Value = serde_json::from_str(render_report).unwrap();
    assert_eq!(
        render_report["diagnostics"][0]["code"],
        code::RENDER_PNG_ENCODE
    );
    let missing: Vec<&str> = code::ALL
        .iter()
        .map(|(c, _)| *c)
        .filter(|c| !NOT_YET.contains(c) && *c != code::RENDER_PNG_ENCODE && !have.contains(*c))
        .collect();
    assert!(
        missing.is_empty(),
        "owned codes without an example in examples/errors: {missing:?}"
    );
    let known: BTreeSet<&str> = code::ALL.iter().map(|(c, _)| *c).collect();
    for c in &have {
        assert!(
            known.contains(c.as_str()),
            "{c}: example for an unknown code"
        );
        assert!(
            !NOT_YET.contains(&c.as_str()),
            "{c}: reserved codes have no example yet"
        );
    }
}

/// T009: a setup file can ask for geometry resolution, and the runner adds its diagnostics.
#[test]
fn the_runner_resolves_when_the_setup_asks_for_it() {
    let setup = Setup::parse(r#"{"resolve": true, "limits": {"work": 50000000}}"#).unwrap();
    assert!(setup.resolve);
    assert!(
        setup
            .notes
            .iter()
            .any(|n| n.contains("geometry resolution"))
    );
    let doc = "boxscape: \"0.1\"\ntitle: T\nelements:\n  a:\n    type: box\n";
    let plain = error_example::run(doc, &Setup::default());
    let resolved = error_example::run(doc, &setup);
    let direct = boxscape_core::geom::resolve(&plain, &setup.limits);
    let mut want = plain.diagnostics.clone();
    want.extend(direct.diagnostics);
    assert_eq!(resolved.diagnostics, want);
}
