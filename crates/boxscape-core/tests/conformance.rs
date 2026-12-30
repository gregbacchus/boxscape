//! Conformance harness: walks `tests/conformance/*/` and `examples/**/*.boxscape.yaml`.
//!
//! Each fixture directory holds `input.boxscape.yaml`, optionally `canonical.boxscape.yaml`, and
//! `diagnostics.json` (a `ValidationReport`). Set `BOXSCAPE_BLESS=1` to (re)write the expected files,
//! then review the diff by hand before committing.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::path::{Path, PathBuf};

use boxscape_core::diag::ValidationReport;
use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;

fn fixture_dirs() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/conformance");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
        .map(|it| {
            it.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    dirs
}

fn bless() -> bool {
    std::env::var_os("BOXSCAPE_BLESS").is_some()
}

#[test]
fn every_fixture_has_an_input() {
    for dir in fixture_dirs() {
        assert!(
            dir.join("input.boxscape.yaml").is_file(),
            "{} lacks input.boxscape.yaml",
            dir.display()
        );
    }
}

#[test]
fn fixture_canonical_forms_match() {
    for dir in fixture_dirs() {
        let canon_path = dir.join("canonical.boxscape.yaml");
        if !canon_path.is_file() {
            continue;
        }
        let input = std::fs::read(dir.join("input.boxscape.yaml")).unwrap();
        let loaded = boxscape_core::load(&input, &Limits::default(), &InMemoryResolver::new());
        let got = boxscape_core::canon::canonicalize(&loaded).unwrap_or_else(|| {
            panic!(
                "{} did not load cleanly: {:?}",
                dir.display(),
                loaded.diagnostics
            )
        });
        if bless() {
            std::fs::write(&canon_path, &got).unwrap();
        }
        let want = std::fs::read_to_string(&canon_path).unwrap();
        assert_eq!(got, want, "canonical form differs for {}", dir.display());
        // The canonical file is itself a fixed point.
        let again = boxscape_core::load(
            want.as_bytes(),
            &Limits::default(),
            &InMemoryResolver::new(),
        );
        assert_eq!(
            boxscape_core::canon::canonicalize(&again).as_deref(),
            Some(want.as_str())
        );
    }
}

#[test]
fn examples_load_cleanly_and_are_canonical() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let loaded = boxscape_core::load(text.as_bytes(), &Limits::default(), &example_themes());
        let errors: Vec<_> = loaded
            .diagnostics
            .iter()
            .filter(|d| d.severity == boxscape_core::diag::Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{}: {errors:?}", f.display());
        let warnings: Vec<_> = loaded.diagnostics.iter().collect();
        assert!(
            warnings.is_empty(),
            "{} has diagnostics: {warnings:?}",
            f.display()
        );
        let canon = boxscape_core::canon::canonicalize(&loaded).unwrap();
        if bless() {
            std::fs::write(&f, &canon).unwrap();
        }
        assert_eq!(canon, text, "{} is not in canonical form", f.display());
    }
}

/// A resolver holding every `*.theme.yaml` under `examples/`, keyed `./<file name>`.
fn example_themes() -> InMemoryResolver {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files = Vec::new();
    collect_with(&root, ".theme.yaml", &mut files);
    files.sort();
    let mut art = Vec::new();
    collect_with(&root, ".svg", &mut art);
    art.sort();
    let with_art = art.into_iter().fold(InMemoryResolver::new(), |r, f| {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        r.with_asset(format!("./{name}"), std::fs::read(&f).unwrap())
    });
    files.into_iter().fold(with_art, |r, f| {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        r.with_theme(format!("./{name}"), std::fs::read_to_string(&f).unwrap())
    })
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.to_string_lossy().ends_with(".boxscape.yaml") {
            out.push(p);
        }
    }
}

#[test]
fn fixture_diagnostics_match() {
    for dir in fixture_dirs() {
        let input = std::fs::read(dir.join("input.boxscape.yaml")).unwrap();
        let loaded = boxscape_core::load(&input, &Limits::default(), &InMemoryResolver::new());
        let report = ValidationReport::new(loaded.diagnostics);
        let got = serde_json::to_string_pretty(&report).unwrap() + "\n";
        let path = dir.join("diagnostics.json");
        if bless() {
            std::fs::write(&path, &got).unwrap();
        }
        let want = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(got, want, "diagnostics differ for {}", dir.display());
    }
}

/// Theme examples (`*.theme.yaml`) load through a diagram that references them, with no diagnostics.
#[test]
fn theme_examples_load_cleanly() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files = Vec::new();
    collect_with(&root, ".theme.yaml", &mut files);
    assert!(!files.is_empty(), "no theme examples found");
    files.sort();
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(&f).unwrap();
        let resolver = InMemoryResolver::new().with_theme(format!("./{name}"), text);
        let doc = format!("boxscape: \"0.1\"\ntitle: T\ntheme:\n  - ./{name}\n");
        let loaded = boxscape_core::load(doc.as_bytes(), &Limits::default(), &resolver);
        assert!(
            loaded.diagnostics.is_empty(),
            "{name}: {:?}",
            loaded.diagnostics
        );
    }
}

fn collect_with(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            collect_with(&p, suffix, out);
        } else if p.to_string_lossy().ends_with(suffix) {
            out.push(p);
        }
    }
}
