# Conformance fixtures

Each directory here is one fixture:

- `input.boxscape.yaml`: the document under test.
- `canonical.boxscape.yaml`: the expected canonical text (omit when the input has errors).
- `diagnostics.json`: the expected `ValidationReport` (diagnostics only; `[]` when valid).

`tests/conformance.rs` also runs every `examples/**/*.boxscape.yaml` and requires it to load without errors and to be already canonical.
