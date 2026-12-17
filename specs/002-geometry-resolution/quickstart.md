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

The oracle (`tests/support/oracle.rs`, written from the contracts only) recomputes rounding points, spacing positions, cubic control points and marker transforms; any mismatch is a spec or code bug.

## 3. Properties

```bash
cargo test -p boxscape-core --test geom_properties
```

No panic or overflow on generated documents; sibling non-overlap (INV-M5); results unchanged when elements and connectors are reordered (SC-007); resolving twice is byte-identical.

## 4. Cross-platform identity

CI runs the suite on Linux, macOS and Windows; the fixture comparison is exact, so any platform difference fails the build.

## 5. Worked scenarios

- **Stack with gap and centre alignment**: `examples/geometry/stack-row.boxscape.yaml`; change `direction` to `column` and confirm only positions change.
- **Eight connectors on one side**: `examples/geometry/spacing-eight.boxscape.yaml`; eight distinct points, no sharing; two ends written `right@0.5` share one point.
- **Crossing connectors**: `examples/geometry/jumps-basic.boxscape.yaml`; swap declaration order and confirm identical output.
- **Cycle**: `examples/errors/layout.cycle.invalid.yaml` yields errors and no geometry.

## 6. Quality gates and docs

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask schemas && git diff --exit-code schemas/
cargo xtask docs && git diff --exit-code website/
cd website && npm ci && npm run build
```

## Expected outcomes

All fixtures match exactly; oracle and property tests pass; schema and docs show no drift; the website builds.
