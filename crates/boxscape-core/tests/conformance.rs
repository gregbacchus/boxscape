//! Conformance harness: walks `tests/conformance/*/` and `examples/**/*.boxscape.yaml`.
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing
)]
//! Fixture checks are enabled by the loader (T033) and canonical writer (T040).

use std::path::{Path, PathBuf};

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
