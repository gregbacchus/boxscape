# schemas/

Generated JSON Schemas. **Do not hand-edit.**

| File | Describes |
|---|---|
| `diagram.schema.json` | The diagram model (`*.boxscape.yaml`) as the tool reads it |
| `theme.schema.json` | A theme document (`*.theme.yaml`) |
| `geometry.schema.json` | The `Resolution` envelope: `{ "schema_version", "geometry"?, "diagnostics" }` with the resolved elements, connectors and canvas |
| `token-listing.schema.json` | The `TokenListing` envelope: `{ "schema_version", "tokens": [...] }`, every token of a theme stack with kind, value, purpose and origin |
| `diagnostic.schema.json` | The `ValidationReport` envelope: `{ "schema_version", "diagnostics": [...] }` |

Regenerate with `cargo xtask schemas`. CI runs `cargo xtask schemas && git diff --exit-code schemas/`
and `tests/schema_drift.rs` compares the committed files with the generated ones (INV-C1).
