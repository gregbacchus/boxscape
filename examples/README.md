# examples/

Sample diagrams used by the tests, the docs and the website. Everything here is executed:

- `**/*.boxscape.yaml` are valid diagrams. `tests/conformance.rs` loads each one, requires **zero diagnostics** (no warnings either), and requires it to already be in canonical form.
- `themes/*.boxscape.yaml` show each built-in theme (`compact`, `vivid`, `night`), stacking (`stacked`) and the palette (`palette-classes`, `palette-tokens`); `themed/architecture-*` is one diagram under two themes.
- `**/*.theme.yaml` are theme files. The same harness loads each through a diagram that references it.
- `errors/<code>.invalid.yaml` are deliberately invalid documents, one per diagnostic code this version raises, with an optional `<code>.setup.json` (tightened limits, in-memory theme files). `tests/error_catalogue.rs` checks each raises its code, and `cargo xtask docs` shows them with their real output on the errors reference page.
- `geometry/` holds fixtures for geometry resolution: each `*.boxscape.yaml` has a sibling `*.geometry.json` that `tests/geom_conformance.rs` compares byte for byte. The expected files are derived **by hand** from the contracts (the comment block at the top of each fixture); never regenerate them from the resolver to make a test pass.
- `tests/doc_coverage.rs` fails if a property, enum value, anchor, marker, style property or built-in token has no example here.

To rewrite the valid examples into canonical form: `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance`, then review the diff.
