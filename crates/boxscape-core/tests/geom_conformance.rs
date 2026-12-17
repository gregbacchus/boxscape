//! Geometry conformance: every `examples/geometry/*.boxscape.yaml` resolves to exactly its sibling
//! `*.geometry.json` (INV-Q4). The expected files are derived by hand (see `examples/geometry/README.md`)
//! and this test never rewrites them.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::{Path, PathBuf};

use boxscape_core::geom::resolve;
use boxscape_core::limits::Limits;
use boxscape_core::resolver::InMemoryResolver;

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/geometry")
}

fn inputs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.to_string_lossy().ends_with(".boxscape.yaml"))
        .collect();
    v.sort();
    v
}

fn expected(input: &Path) -> PathBuf {
    PathBuf::from(
        input
            .to_string_lossy()
            .replace(".boxscape.yaml", ".geometry.json"),
    )
}

/// Every `*.theme.yaml` beside the fixtures, keyed `./<file name>`.
fn themes() -> InMemoryResolver {
    let mut r = InMemoryResolver::new();
    for e in std::fs::read_dir(dir()).unwrap().filter_map(Result::ok) {
        let p = e.path();
        if p.to_string_lossy().ends_with(".theme.yaml") {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            r = r.with_theme(format!("./{name}"), std::fs::read_to_string(&p).unwrap());
        }
    }
    r
}

fn render(input: &Path) -> String {
    let bytes = std::fs::read(input).unwrap();
    let loaded = boxscape_core::load(&bytes, &Limits::default(), &themes());
    assert!(
        loaded.is_valid(),
        "{} does not load cleanly: {:#?}",
        input.display(),
        loaded.diagnostics
    );
    let out = resolve(&loaded, &Limits::default());
    // Determinism (INV-D1): a second resolution is byte-identical.
    let again = resolve(&loaded, &Limits::default());
    let a = serde_json::to_string_pretty(&out).unwrap();
    assert_eq!(
        a,
        serde_json::to_string_pretty(&again).unwrap(),
        "{} is not deterministic",
        input.display()
    );
    a + "\n"
}

#[test]
fn there_are_geometry_fixtures() {
    assert!(inputs().len() >= 30, "fixtures went missing");
}

#[test]
fn every_fixture_has_an_expected_file_and_vice_versa() {
    for input in inputs() {
        assert!(
            expected(&input).is_file(),
            "{} has no expected geometry file",
            input.display()
        );
    }
    for e in std::fs::read_dir(dir()).unwrap().filter_map(Result::ok) {
        let p = e.path();
        if p.to_string_lossy().ends_with(".geometry.json") {
            let input = PathBuf::from(
                p.to_string_lossy()
                    .replace(".geometry.json", ".boxscape.yaml"),
            );
            assert!(input.is_file(), "{} has no input", p.display());
        }
    }
}

#[test]
fn every_fixture_resolves_to_its_expected_geometry() {
    let mut differing = Vec::new();
    for input in inputs() {
        let got = render(&input);
        let want = std::fs::read_to_string(expected(&input)).unwrap();
        if got != want {
            differing.push(input.file_name().unwrap().to_string_lossy().to_string());
        }
    }
    assert!(differing.is_empty(), "geometry differs for: {differing:#?}");
}

#[test]
fn every_fixture_starts_with_its_hand_derivation() {
    for input in inputs() {
        let text = std::fs::read_to_string(&input).unwrap();
        assert!(
            text.starts_with("# Hand derivation"),
            "{} lacks a derivation comment",
            input.display()
        );
    }
}
