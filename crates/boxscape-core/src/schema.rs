//! JSON Schema generation for the committed files in `schemas/` (INV-C1).
//!
//! Schemas are derived from the model types, never hand-written. `cargo xtask schemas` writes them;
//! `tests/schema_drift.rs` fails when the committed copies differ.

use schemars::{JsonSchema, schema_for};

use crate::diag::ValidationReport;
use crate::geom::result::Resolution;
use crate::model::diagram::Diagram;
use crate::model::theme::ThemeDoc;
use crate::theme::TokenListing;

fn render<T: JsonSchema>() -> String {
    let schema = schema_for!(T);
    // INVARIANT: a schema built from derived types is plain JSON and always serialises.
    let mut text = serde_json::to_string_pretty(&schema).unwrap_or_default();
    text.push('\n');
    text
}

/// Every generated schema as `(file name, content)`, in a fixed order.
#[must_use]
pub fn all() -> Vec<(&'static str, String)> {
    vec![
        ("diagram.schema.json", render::<Diagram>()),
        ("theme.schema.json", render::<ThemeDoc>()),
        ("diagnostic.schema.json", render::<ValidationReport>()),
        ("geometry.schema.json", render::<Resolution>()),
        ("token-listing.schema.json", render::<TokenListing>()),
    ]
}
