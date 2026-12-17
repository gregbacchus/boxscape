# examples/

Sample diagrams used by the tests, the docs and the website. Everything here is executed:

- `**/*.boxscape.yaml` are valid diagrams. `tests/conformance.rs` loads each one, requires **zero diagnostics** (no warnings either), and requires it to already be in canonical form.
- `themes/*.boxscape.yaml` show each built-in theme (`compact`, `vivid`, `night`), stacking (`stacked`) and the palette (`palette-classes`, `palette-tokens`); `themed/architecture-*` is one diagram under two themes.
- `**/*.theme.yaml` are theme files. The same harness loads each through a diagram that references it.
- `errors/<code>.invalid.yaml` are deliberately invalid documents, one per diagnostic code this version raises, with an optional `<code>.setup.json` (tightened limits, in-memory theme files). `tests/error_catalogue.rs` checks each raises its code, and `cargo xtask docs` shows them with their real output on the errors reference page.
- `geometry/` holds fixtures for geometry resolution: each `*.boxscape.yaml` has a sibling `*.geometry.json` that `tests/geom_conformance.rs` compares byte for byte. The expected files are derived **by hand** from the contracts (the comment block at the top of each fixture); never regenerate them from the resolver to make a test pass.
- `tests/doc_coverage.rs` fails if a property, enum value, anchor, marker, style property or built-in token has no example here.

To rewrite the valid examples into canonical form: `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance`, then review the diff.

## Visual snapshots

Browse the [reviewed SVG images](../crates/boxscape-core/tests/visual/) by example directory. The website’s **Examples** reference pairs each diagram with its image. Theme definitions have no drawing of their own. Some geometry fixtures deliberately show overlap, text overflow or zero-sized elements.

Run `cargo test -p boxscape-core --test conformance visual` to check the images and reference links. The workspace test suite runs these checks in CI. Each preview uses the resolved layout and effective styles. Tests compare exact SVG bytes, so differences in how viewers rasterize fonts are outside coverage.

To review a change, run the following from the repository root.

```sh
BOXSCAPE_PREVIEW=1 cargo test -p boxscape-core --test conformance visual_snapshots
```

This writes candidates under `target/visual/` and still fails on differences. Open each changed candidate alongside its baseline. For an intentional change, copy only the reviewed SVG to the corresponding path under `crates/boxscape-core/tests/visual/`. Remove stale baselines for deleted diagrams. Run `cargo xtask docs` after example changes and rerun the tests. The hand-derived geometry JSON files are a separate contract.
