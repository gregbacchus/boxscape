//! The `skills.*` error codes match `contracts/errors.md` (INV-C2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::collections::BTreeMap;
use std::path::Path;

use boxscape_core::skills::error::SkillsError;

fn catalog() -> BTreeMap<String, u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../specs/007-agent-skills/contracts/errors.md");
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = BTreeMap::new();
    for line in text.lines().filter(|l| l.starts_with("| `skills.")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let code = cells[1].trim_matches('`').to_string();
        out.insert(code, cells[2].parse().unwrap());
    }
    out
}

fn samples() -> Vec<SkillsError> {
    SkillsError::samples()
}

#[test]
fn every_code_is_in_the_catalog_and_back() {
    let table = catalog();
    let mut seen = BTreeMap::new();
    for e in samples() {
        seen.insert(e.code().to_string(), e.exit_class());
    }
    assert_eq!(
        seen, table,
        "code or exit class differs from contracts/errors.md"
    );
    let mut listed: Vec<_> = SkillsError::CODES.to_vec();
    listed.sort_unstable();
    assert_eq!(listed, table.keys().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn every_error_has_message_hint_and_envelope() {
    for e in samples() {
        assert!(!e.to_string().is_empty(), "{}", e.code());
        assert!(!e.hint().is_empty(), "{}", e.code());
        let v = e.envelope();
        assert_eq!(v["schema_version"], "1");
        assert_eq!(v["error"]["code"], e.code());
        assert!(v["error"]["message"].is_string() && v["error"]["hint"].is_string());
    }
}
