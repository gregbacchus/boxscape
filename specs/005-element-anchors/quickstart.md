# Quickstart: verifying feature 005

Run from the repository root. Every step names the result to expect.

1. **Spelling guard**: `cargo test -p boxscape-core --test spelling` passes; `grep -rIiw "centre\|colour\|grey" schemas examples crates website/src README.md AGENTS.md .agents` finds only the allow-listed files.
2. **Old spelling hint**: `boxscape validate examples/errors/spelling.centre.invalid.yaml --format json` reports `schema.bad_enum` with a hint starting "Spelling is en-US: use 'center'".
3. **Default box**: `boxscape resolve examples/layout/default-box.boxscape.yaml --format json` shows three unstyled boxes of width 160, heights fitted, in the blue fill (resolved style); with `extends: [boxscape/compact@1]` the width is 120.
4. **Anchor table**: `cargo test -p boxscape-core --test geom_conformance anchor-` passes for the nine `anchor-*.boxscape.yaml` fixtures; each expected file's box x, y matches the table in `contracts/element-anchor.md`.
5. **No `at`**: the `anchor-no-at` fixture shows the element's anchor point at the container origin and the container wrapping it.
6. **Panning**: `pan-add-left` and `pan-add-left-after` fixtures: the three original children keep their mutual offsets; the container box grows to the left; no `layout.overflow`.
7. **Relative reference on a panning axis**: a reference to a sibling resolves (`pan-sibling-reference` fixture); `examples/errors/layout.cycle.pan-relative.invalid.yaml` (reference to an outside element) reports `layout.cycle` with the container hint.
8. **Docs**: `cargo xtask docs` and `cargo xtask schemas` leave no diff; `cd website && npm ci && npm run build` passes; `cargo test -p boxscape-core --test doc_coverage` passes.
9. **Images**: `cargo test -p boxscape-cli --test visual` passes; every changed PNG was viewed against its previous version and listed in `migration.md`.
10. **Gates**: fmt, clippy `-D warnings`, test, doc, deny; schema drift.
11. **Stale names**: `grep -rn "default@2\|compact@2\|-v2.theme" . --exclude-dir=target --exclude-dir=node_modules --exclude-dir=.git` finds nothing.
