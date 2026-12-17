# Quickstart: validating 006

Prerequisites: `cargo build`; binary at `target/debug/boxscape`.

1. **Badge (Phase A)**: `examples/text/badge.boxscape.yaml` has a box with `badge: "3"`. Run `boxscape render examples/text/badge.boxscape.yaml -o /tmp/b.png`; the pill straddles the top-right corner. the hand-derived fixture `examples/geometry/badge-*.geometry.json` (checked by `tests/geom_conformance.rs`) shows `badges.top-right` and an unchanged box size.
2. **Connector at a badge**: `examples/text/badge-connector.boxscape.yaml` attaches a connector to `top-right`; the route ends at the pill outline and the published anchor is unchanged.
3. **Maps (Phase B)**: `examples/text/zones.boxscape.yaml` uses `{top-left: Title, bottom: Caption}` and a zone with `class: muted`; `texts` lists both and `center` text is unchanged for plain strings.
4. **Fit (Phase C)**: `examples/text/zones-fit.boxscape.yaml` has `size: fit` boxes with a lone `top-left`, a left+center+right row and mixed sizes; sizes equal the hand-derived fixtures in `examples/geometry/text-*.geometry.json`.
5. **Errors**: `examples/errors/<code>.invalid.yaml` exists for each new code (`tests/error_catalog.rs`); `boxscape render` on one exits 3 with every problem and its hint.
6. **Gates**: fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo xtask schemas` and `docs` (no drift), `cd website && npm run build`.

Expected results are in [contracts/](./contracts/); the example paths above are the planned layout and are fixed in tasks.md.
