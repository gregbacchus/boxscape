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

fn render(input: &Path) -> String {
    let bytes = std::fs::read(input).unwrap();
    let loaded = boxscape_core::load(&bytes, &Limits::default(), &InMemoryResolver::new());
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
    assert!(inputs().len() >= 10, "fixtures went missing");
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
    for input in inputs() {
        let got = render(&input);
        let want = std::fs::read_to_string(expected(&input)).unwrap();
        assert_eq!(got, want, "geometry differs for {}", input.display());
    }
}

#[test]
fn every_fixture_has_a_hand_derivation_entry() {
    let text = std::fs::read_to_string(dir().join("derivations.md")).unwrap();
    for input in inputs() {
        let name = input
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".boxscape.yaml", "");
        assert!(
            text.contains(&format!("\n## {name}\n")),
            "derivations.md lacks a section for {name}"
        );
    }
}
