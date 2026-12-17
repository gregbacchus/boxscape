# Quickstart: Validating Geometry Resolution

Prerequisites: Rust toolchain from `rust-toolchain.toml`; Node 22 for the website build. Commands run from the repository root.

## 1. Conformance fixtures

```bash
cargo test -p boxscape-core --test geom_conformance
```

Each `examples/geometry/*.boxscape.yaml` is resolved and compared to its `*.geometry.json` expected file, coordinate for coordinate. Expected files are hand-derived from `contracts/` (see each fixture's header comment for the derivation). Rewriting them is deliberate, never automatic.

## 2. Independent oracle

```bash
cargo test -p boxscape-core --test geom_oracle
```

The oracle (`tests/support/geom_oracle.rs`, written from the contracts only) recomputes rounding, the integer square root and spacing positions and order (up to eight ends on one side); any mismatch is a spec or code bug. Cubic control points and marker transforms are covered by hand-derived unit tests (`geom_route_*.rs`, `geom_markers.rs`), not by the oracle.

## 3. Properties

```bash
cargo test -p boxscape-core --test geom_properties
```

No panic or overflow on generated documents; sibling non-overlap (INV-M5); results unchanged when elements and connectors are reordered (SC-007); resolving twice is byte-identical.

## 4. Cross-platform identity

CI runs the suite on Linux, macOS and Windows; the fixture comparison is exact, so any platform difference fails the build.

## 5. Worked scenarios

- **Stack with gap and centre alignment**: `examples/geometry/stack-row.boxscape.yaml`; change `direction` to `column` and confirm only positions change.
- **Connectors on one side**: `tests/geom_oracle.rs` spaces one to eight ends on a side and checks each point; `tests/geom_spacing.rs` covers explicit fractions and sharing a point with equal `right@0.5`.
- **Crossing connectors**: `examples/geometry/jump-crossing.boxscape.yaml`; `declaration_order_changes_nothing` in `tests/geom_oracle.rs` confirms declaration order is irrelevant.
- **Cycle**: `examples/errors/layout.cycle.invalid.yaml` yields errors and no geometry.

## 6. Quality gates and docs

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask schemas && git diff --exit-code schemas/
cargo xtask docs && git diff --exit-code website/
cargo test --release -p boxscape-core --test geom_perf -- --ignored
cd website && npm ci && npm run build
```

## Expected outcomes

All fixtures match exactly; oracle and property tests pass; schema and docs show no drift; the website builds.
