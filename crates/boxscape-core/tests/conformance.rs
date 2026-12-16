//! Conformance harness: walks `tests/conformance/*/` and `examples/**/*.boxscape.yaml`.
//!
//! Each fixture directory holds `input.boxscape.yaml`, optionally `canonical.boxscape.yaml`, and
//! `diagnostics.json` (a `ValidationReport`). Set `BOXSCAPE_BLESS=1` to (re)write the expected files,
//! then review the diff by hand before committing.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing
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
