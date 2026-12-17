# schemas/

Generated JSON Schemas. **Do not hand-edit.**

| File | Describes |
|---|---|
| `diagram.schema.json` | The diagram model (`*.boxscape.yaml`) as the tool reads it |
| `theme.schema.json` | A theme document (`*.theme.yaml`) |
| `diagnostic.schema.json` | The `ValidationReport` envelope: `{ "schema_version", "diagnostics": [...] }` |

Regenerate with `cargo xtask schemas`. CI runs `cargo xtask schemas && git diff --exit-code schemas/`
and `tests/schema_drift.rs` compares the committed files with the generated ones (INV-C1).
