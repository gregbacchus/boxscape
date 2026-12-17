//! Committed JSON Schemas equal the generated ones (INV-C1), and no schema property stores computed
//! geometry (FR-016a).
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::pedantic
)]

use std::path::Path;

use boxscape_core::schema;

fn committed(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas")
        .join(name);
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}; run `cargo xtask schemas`", p.display()))
}

#[test]
fn committed_schemas_match_the_generated_ones() {
    for (name, text) in schema::all() {
        assert_eq!(
            committed(name),
            text,
            "{name} drifted; run `cargo xtask schemas` and commit"
        );
    }
}

#[test]
fn generation_is_deterministic() {
    assert_eq!(schema::all(), schema::all());
}

#[test]
fn the_schemas_exist_with_stable_names() {
    let names: Vec<_> = schema::all().into_iter().map(|(n, _)| n).collect();
    assert_eq!(
        names,
        [
            "diagram.schema.json",
            "theme.schema.json",
            "diagnostic.schema.json",
            "geometry.schema.json",
            "token-listing.schema.json"
        ]
    );
}

#[test]
fn the_report_envelope_carries_a_schema_version() {
    let (_, text) = schema::all()
        .into_iter()
        .find(|(n, _)| *n == "diagnostic.schema.json")
        .unwrap();
    assert!(text.contains("schema_version"));
    assert!(text.contains("\"diagnostics\""));
}

/// FR-016a: the file never stores resolved positions or sizes, so no property may be named like one.
#[test]
fn no_property_carries_computed_geometry() {
    const FORBIDDEN: &[&str] = &[
        "resolved",
        "computed",
        "layout_result",
        "bbox",
        "bounds",
        "absolute_x",
        "absolute_y",
    ];
    fn walk(v: &serde_json::Value, found: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(serde_json::Value::Object(props)) = m.get("properties") {
                    for k in props.keys() {
                        if FORBIDDEN.contains(&k.as_str()) {
                            found.push(k.clone());
                        }
                    }
                }
                m.values().for_each(|c| walk(c, found));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|c| walk(c, found)),
            _ => {}
        }
    }
    for (name, text) in schema::all() {
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut found = Vec::new();
        walk(&v, &mut found);
        assert!(found.is_empty(), "{name}: {found:?}");
    }
}
