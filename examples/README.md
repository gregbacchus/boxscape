# examples/

Sample diagrams used by the tests, the docs and the website. Everything here is executed:

- `**/*.boxscape.yaml` are valid diagrams. `tests/conformance.rs` loads each one, requires **zero diagnostics** (no warnings either), and requires it to already be in canonical form.
- `**/*.theme.yaml` are theme files. The same harness loads each through a diagram that references it.
- `errors/<code>.invalid.yaml` are deliberately invalid documents, one per diagnostic code this version raises, with an optional `<code>.setup.json` (tightened limits, in-memory theme files). `tests/error_catalogue.rs` checks each raises its code, and `cargo xtask docs` shows them with their real output on the errors reference page.
- `tests/doc_coverage.rs` fails if a property, enum value, anchor, marker, style property or built-in token has no example here.

To rewrite the valid examples into canonical form: `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance`, then review the diff.
