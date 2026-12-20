# examples/

Sample diagrams used by the tests, the docs and the website. Everything here is executed:

- `**/*.boxscape.yaml` are valid diagrams. `tests/conformance.rs` loads each one, requires **zero diagnostics** (no warnings either), and requires it to already be in canonical form.
- `themes/*.boxscape.yaml` show each built-in theme (`compact`, `vivid`, `night`), stacking (`stacked`) and the palette (`palette-classes`, `palette-tokens`); `themed/architecture-*` is one diagram under two themes.
- `**/*.theme.yaml` are theme files. The same harness loads each through a diagram that references it.
- `errors/<code>.invalid.yaml` are diagnostic examples that accept an optional `<code>.setup.json` for tightened limits or in-memory theme files. `tests/error_catalog.rs` checks each raises its code. `errors/render.png_encode.report.json` is verified by a test that forces an encoder failure. `cargo xtask docs` shows the reports on the errors reference page.
- `errors/canvas-overflow.yaml` shows how curve control points can make an automatic canvas exceed the geometry range. `tests/geom_canvas.rs` checks that resolution reports `resolve.overflow` at `canvas`.
- `geometry/` holds fixtures for geometry resolution: each `*.boxscape.yaml` has a sibling `*.geometry.json` that `tests/geom_conformance.rs` compares byte for byte. The expected files are derived **by hand** from the contracts (the comment block at the top of each fixture); never regenerate them from the resolver to make a test pass.
- The shipped skills in `skills/` own their examples (`skills/<name>/examples/`, found by `boxscape skills examples`). They are validated and kept canonical by `crates/boxscape-core/tests/skills_content.rs`, not by this folder's harness.
- `tests/doc_coverage.rs` fails if a property, enum value, anchor, marker, style property or built-in token has no example here.

To rewrite the valid examples into canonical form: `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance`, then review the diff.

## Visual snapshots

The [label gap example](connectors/label-gaps.boxscape.yaml) exercises successive gaps on a shared background. [Containers and sizing](layout/containers-and-sizing.boxscape.yaml) includes siblings in a clipped grid. The core `render_efficiency` tests extend these cases to large canvases and many siblings.

Each diagram has a PNG under `crates/boxscape-cli/tests/snapshots/default/`, produced by `boxscape render --default-theme`. Diagrams that use overrides also have an authored snapshot. The website shows the authored image where available.

```sh
cargo test -p boxscape-cli --test visual
```

A changed image leaves `expected.png`, `actual.png` and, when pixels differ, `diff.png` under `target/visual-diffs/`. CI uploads these files when the suite fails. Use `INSTA_GLOB_FILTER='**/services.boxscape.yaml'` to focus on a single source file.

Review the image changes before accepting them. Use `INSTA_UPDATE=new` to stage candidates and `cargo insta review` to accept or reject the corresponding binary snapshots. Remove snapshots for deleted examples and regenerate the examples reference with `cargo xtask docs`.

The PNG renderer bundles Inter and JetBrains Mono in regular and bold. The original font licenses are in `crates/boxscape-core/fonts/`.
