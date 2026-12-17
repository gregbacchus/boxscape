# Contract: Resolved Geometry Result

Implements G-070 to G-074. Structure in `data-model.md`.

- **Function**: `geom::resolve(&loaded, &limits)` takes the `Loaded` result of 001's `load` (the validated model, its resolved themes and its source spans, used to locate diagnostics) and returns a `Resolution`. It is pure (INV-D2): no clock, I/O, environment, RNG or network.
- **Preconditions**: the document loaded without errors. Resolution never reports a condition a validator could have caught; if it receives an unvalidated model it returns the structured validation errors rather than panicking.
- **All or nothing**: any error (`layout.cycle`, `resolve.overflow`, `limit.work`, and so on) yields no geometry and the complete list of errors, all found in one pass (INV-I4). Warnings accompany a successful result.
- **Determinism**: output is byte-identical for the same input and options across platforms (INV-D1). Maps are ordered by id (byte order); lists follow the orders defined in the contracts (flow order, sorted segment order, ascending ids). No hash iteration.
- **Budget**: each element, text code point step, segment pair test and spacing step spends from `limit.work`; exceeding it is `limit.work` (error).
- **Schema**: `schemas/geometry.schema.json` is generated from the Rust types (`cargo xtask schemas`) and drift-checked in CI (INV-C1); the result carries `schema_version: "1"` (INV-C3) and fields are added only in minor versions.
- **Rounded bends (feature 003)**: `ConnectorGeometry` may carry `corners`, a list of `{ bend, from, control, to }` produced by the `route.radius` property; it is absent when the radius is 0 or nothing rounds, so older output is unchanged and `schema_version` stays `"1"` (additive). `path` stays the exact polyline. Rules: `specs/003-modern-themes/contracts/connector-rounding.md`.
- **Canonical JSON**: lengths use the same decimal formatting as 001 numbers (no trailing zeros); the JSON writer emits keys in the order of the data model.
