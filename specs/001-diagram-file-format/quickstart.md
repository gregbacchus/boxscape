# Quickstart: Validating the Diagram File Format

The CLI and MCP server are separate features, so validation for this feature runs through `cargo test` against fixtures. Details of the format live in [contracts/](contracts/) and [data-model.md](data-model.md); this guide only shows how to prove it works.

## Prerequisites

- Rust stable (see `rust-toolchain.toml`), `cargo`.
- Optional for docs: Node 22 (`website/`).

## 1. Run the quality gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## 2. Conformance fixtures (FR-041, SC-003, SC-006, SC-008)

Each fixture directory under `crates/boxscape-core/tests/conformance/` has `input.boxscape.yaml`, and expected `canonical.boxscape.yaml` and `diagnostics.json` (feature 002 adds `geometry.json`).

```bash
cargo test -p boxscape-core --test conformance
```

Expected: every fixture's canonical output is byte-identical to the expected file; canonicalizing twice is a no-op; deliberately broken fixtures report **all** expected diagnostics in one pass with codes from `contracts/errors.md`.

## 3. Edit locality and merge cleanliness (SC-001, SC-002)

```bash
cargo test -p boxscape-core --test locality
```

Expected: property tests show that moving one element or changing one class changes ≤ 3 canonical lines, and that edits to different elements three-way-merge (`diffy`) without conflict in ≥ 95% of 1 000 generated trials.

## 4. Round-trip and parser safety (INV-M1, INV-S2)

```bash
cargo test -p boxscape-core --test roundtrip --test parser_fuzz
```

Expected: parse → canonical → parse is the identity on the model; arbitrary bytes never panic; every canonical document also parses identically under the oracle YAML parser.

## 5. Schema drift (INV-C1)

```bash
cargo run -p xtask -- schemas
git diff --exit-code schemas/
cargo test -p boxscape-core --test schema_drift
```

Expected: no diff; the committed schemas equal the generated ones.

## 6. Themes (SC-004)

```bash
cargo test -p boxscape-core --test theme_cascade --test theme_extends --test theme_switch --test theme_builtin_pinned --test theme_builtin_slots
```

Expected: switching the single `theme:` reference on a fixture changes resolved styles with zero element edits; layer precedence tests (theme < diagram < container < inline) pass.

## 7. Geometry (feature 002, not part of 001; SC-009, SC-011)

```bash
cargo test -p boxscape-core --test geometry
```

Expected: resolved geometry equals the `geometry.json` snapshots exactly on Linux, macOS, and Windows (CI matrix).

## 8. Performance (SC-010)

```bash
cargo test -p boxscape-core --release --test perf -- --ignored
```

Expected: parse + validate of the 5 000-element fixture completes in under 2 s.

## 9. Documentation (INV-Q4, INV-Q2)

```bash
cd website && npm ci && npm run build
```

Expected: the build succeeds and the generated error-code and schema reference pages match `contracts/errors.md` and `schemas/`.
