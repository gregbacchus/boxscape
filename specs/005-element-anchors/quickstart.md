# Quickstart: verifying feature 005

Run from the repository root. Every step names the result to expect; the last column records the run on the implementation branch.

| # | Step | Expect | Result |
|---|---|---|---|
| 1 | `cargo test -p boxscape-core --test spelling` | passes (guard over code, docs, examples, schemas; allow-list only) | pass |
| 2 | the old-spelling hint tests in `spelling.rs` | `schema.bad_enum` hint starts "Spelling is en-US: use 'center'" | pass |
| 3 | `cargo test -p boxscape-core --test theme_size_defaults` and `cargo run -p boxscape-cli -- render examples/layout/default-box-sizes.boxscape.yaml -o out.png` | unsized boxes are 160 wide (compact 120), height fitted, blue | pass; image reviewed |
| 4 | `cargo test -p boxscape-core --test geom_layout_anchor --test geom_conformance` | the nine anchor points match the table in `contracts/element-anchor.md`; `anchor-all-nine` fixture matches its hand derivation | pass |
| 5 | `anchor-no-at` fixture | the anchor point sits at the local origin | pass |
| 6 | `cargo test -p boxscape-core --test geom_pan` | adding a child to the left grows the container leftward; mutual offsets of the others are unchanged (proptest); no `layout.overflow` | pass (18 tests) |
| 7 | `geom_pan` relative-reference tests and `examples/errors/layout.cycle.invalid.yaml` | sibling reference resolves; outside or container reference reports `layout.cycle` with the container hint | pass |
| 8 | `cargo xtask docs && cargo xtask schemas` leave no diff; `cd website && npm ci && npm run build`; `cargo test -p boxscape-core --test doc_coverage` | no diff; 29 pages; passes | pass |
| 9 | `cargo test -p boxscape-cli --test visual` | passes; every changed PNG was viewed and is listed in `migration.md` | pass |
| 10 | fmt, clippy `-D warnings`, test, doc, `cargo deny check`, schema drift | all clean | pass |
| 11 | `grep -rn "default@2\|compact@2\|-v2.theme"` outside `specs/` | nothing | pass (only deliberate mentions in specs 003, 004, 005) |

The CLI has no separate `validate` or `resolve` command; resolution is covered by the library tests.
