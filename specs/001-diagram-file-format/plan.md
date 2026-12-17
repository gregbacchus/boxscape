# Implementation Plan: Diagram File Format

**Branch**: `001-diagram-file-format` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

## Summary

Deliver the boxscape diagram **file format** as library code and contracts in `boxscape-core`: a restricted-YAML parser and canonical writer, a typed model, reference/semantic validation with a coded diagnostics catalogue, a generated JSON Schema, themes and the cascade, and conformance fixtures. Approach: hand-written subset parser (comments and spans preserved) → typed `serde`/`schemars` model → validator → canonical writer; deterministic decimal fixed-point numerics; external content injected through a `Resolver` trait so the core stays pure.

### What ships in this feature (scope split decided)

Scope was split: **this feature (001) delivers the format core**; geometry resolution, tables/ERD, annotations, and mind maps/icons/SVG are follow-on features that build on the same spec and contracts (see spec.md "Feature Scope and Roadmap"). Each later feature adds element types or semantics via a **minor format version**, keeps earlier fixtures passing, and updates the documentation for what it ships.

| Inc. | Delivers | Stories | Notes |
|---|---|---|---|
| **1 Foundation** | YAML subset parser/emitter, canonical form, model for `box`, `container`, `text`, `connector` (data only), value-form grammar, ids, header metadata, `Limits`, diagnostics type | US1, US2 | Edit-locality, round-trip, merge tests (SC-001..003) |
| **2 Validation & schema** | Reference/uniqueness/structure validation (including static value-form cycle checks, anchor-name validity, slot validity), error catalogue, generated JSON Schema in `schemas/` + drift test, version handling | US9 (and US1 validity, data halves of US4/US5) | SC-005 (fixtures), SC-006, SC-010 |
| **3 Themes** | Rule language, cascade, tokens, `extends`, built-in light/dark/mono themes (for the core element types), scoped stylesheets, slot layouts as data | US3 | SC-004 |
| **4 Docs & fixtures** | Website format reference (generated pieces + concepts guide), README, worked examples for the core types, INV-Q5 coverage test, conformance suite | all of 001 (FR-041 for the core) | Docs are updated in every increment; this one consolidates |

### Follow-on features (seeded from this spec; not created yet)

| Feature | Seed | Depends on | Governing invariant notes |
|---|---|---|---|
| **002 geometry-resolution** | Fixed-point `Len`, text measurement tables, container layout, anchor geometry, default elbow route, jumps, overflow, resolved-geometry snapshots, cross-OS CI | 001 | **INV-M5 amendment required before it can claim compliance** (see Constitution Check) |
| **003 tables-and-erd** | Table/entity elements, row anchors, cardinality notations | 001, 002 | |
| **004 callouts-and-annotations** | Callouts, notes, markers, legend, lead-lines, auto-placement | 001, 002 | |
| **005 mind-maps-icons-svg** | Mind maps, `boxscape-icons` crate, custom SVG and anchors | 001, 002 | Icon licences/NOTICE |

The contracts in `contracts/` already describe the whole format so that later features implement an agreed design; each contract file notes which feature delivers it.

## Technical Context

**Language/Version**: Rust (stable, edition 2024, pinned in `rust-toolchain.toml`; MSRV 1.85)

**Primary Dependencies** (this feature): `serde`, `serde_json` (diagnostics, schema), `schemars` 1.x (schema generation), `thiserror`. Dev: `insta`, `proptest`, `saphyr-parser` (YAML oracle), `diffy` (merge-cleanliness tests). No YAML runtime dependency (research R1). Later features add `libm` (002) and the `boxscape-icons` data crate (005).

**Storage**: Files on disk are loaded at the edges (CLI/MCP, later features); the core takes bytes/strings plus a `Resolver`. N/A in core.

**Testing**: `cargo test` with unit tests, `proptest` properties (round-trip, edit-locality, parser never panics, merge cleanliness), `insta` snapshots (diagnostics, canonical output), conformance fixtures in `examples/` and `crates/boxscape-core/tests/conformance/`; YAML-oracle cross-check. (Resolved-geometry snapshots and the `libm` cross-OS matrix arrive with 002.)

**Target Platform**: Linux, macOS, Windows (x86-64, ARM64); results identical across them.

**Project Type**: Library crate (`boxscape-core`) in the existing Cargo workspace, plus an `xtask` crate for the schema generator; CLI/MCP are out of scope here.

**Performance Goals**: Parse + validate a 5 000-element document in < 2 s on a typical developer machine (SC-010); canonicalise the same in < 1 s.

**Constraints**: Pure core (no I/O, clock, env, RNG, network; INV-D2); `#![forbid(unsafe_code)]`; no `unwrap`/`expect`/`panic!` outside tests; resource limits per research R9; all geometry in decimal fixed-point; deterministic ordering everywhere.

**Scale/Scope**: Documents up to 4 MiB, 20 000 elements, nesting depth 32. This feature covers the format core (45 of the spec's 84 requirement items; the rest are tagged for 002 to 005, with partial deliveries noted inline).

## Constitution Check

*GATE: passes with the items below; re-checked after Phase 1.*

| Principle / invariant | Status | Notes |
|---|---|---|
| I. Agent-first | ✅ | Stable diagnostic codes with hints, all errors in one pass, self-describing schema. |
| II. One core, thin frontends | ✅ | All logic in `boxscape-core`; CLI/MCP later. |
| III. Deterministic and pure | ✅ with design | I/O through a `Resolver` trait (R6); decimal fixed-point + `libm` arrive with 002 (R3). |
| IV. Test-first | ✅ | Tasks will be ordered failing-test-first; conformance fixtures defined before code. |
| V. Contracts versioned/generated | ✅ with design | JSON Schema is **generated** into `schemas/`, drift-tested in CI; `contracts/` holds prose only (no second schema). Add the schema-drift CI step (currently a TODO in `ci.yml`). |
| VI. Untrusted input | ✅ | Hand-written parser is fuzz-tested; `Limits` enforced in lexer/validator; SVG sanitised. |
| VII. Simplicity | ⚠ justified | Custom parser, extra crates: see Complexity Tracking. |
| INV-D1/D2/D3 | ✅ | See above; ordered maps only; no hash iteration into output. |
| INV-M1 round-trip, INV-M4 id uniqueness | ✅ | Property tests. |
| INV-M5 (amended) | ✅ | Amended to "auto-layout never overlaps siblings or yields non-finite coordinates; explicit overlap is a warning", which matches the spec. Enforced from feature 002; 001 computes no layout. |
| INV-C1 schema drift | ✅ | New CI step and a test comparing generated schema to `schemas/`. |
| INV-C2/C3 errors, schema_version | ✅ | Catalogue in `contracts/errors.md`; `ValidationReport { schema_version, diagnostics }` is defined in core (T007). |
| VI/INV-S1 time limits | ✅ with design | The pure core has no clock (INV-D2), so it enforces a deterministic work budget (`limit.work`, research R9); wall-clock timeouts are enforced by the CLI/MCP frontends. |
| INV-S1..S3 | ✅ | Limits, parser no-panic, SVG/URL safety, escaping contract in metadata-embedding. |
| INV-Q4 docs with change | ⚠ planned | Each increment updates README and a `website/` page; see Documentation below. |

**Post-design re-check**: no new violations introduced by Phase 1 design; no open governance items remain.

## Project Structure

### Documentation (this feature)

```text
specs/001-diagram-file-format/
├── plan.md              # This file
├── research.md          # Phase 0: decisions with verified facts
├── data-model.md        # Phase 1: entities, property names, validation rules
├── quickstart.md        # Phase 1: how to validate the feature via cargo test
├── contracts/           # Phase 1: normative prose contracts (no hand-written schema)
│   ├── README.md
│   ├── yaml-subset.md
│   ├── value-forms.md
│   ├── theme-rules.md
│   ├── anchors.md
│   ├── algorithms.md
│   ├── errors.md
│   └── metadata-embedding.md
├── checklists/requirements.md
└── tasks.md             # Phase 2 ($speckit-tasks; not created here)
```

### Source Code (repository root)

```text
crates/
├── boxscape-core/
│   ├── src/
│   │   ├── lib.rs
│   │   ├── limits.rs          # Limits struct (R9)
│   │   ├── diag.rs            # Diagnostic, Severity, Location, codes
│   │   ├── yaml/              # subset lexer, parser (Node + spans + comments), emitter
│   │   ├── model/             # serde+schemars types: diagram, element, container, table, connector, callout, theme…
│   │   ├── value.rs           # value-form grammar, Len (fixed-point), references
│   │   ├── canon.rs           # canonical writer, edit-locality rules
│   │   ├── validate/          # references, uniqueness, structure, ERD, SVG safety, limits
│   │   ├── resolver.rs        # Resolver trait (themes, svg, icons)
│   │   ├── theme/             # rule language, selectors, cascade, built-in themes (data)
│   │   └── schema.rs          # schema generation entry point
│   │   # later features add: geom/ (002), tables/ (003), annotations/ (004), mindmap/ and svg/ (005)
│   └── tests/
│       ├── conformance/       # fixture-driven: input → canonical + diagnostics + geometry snapshots
│       ├── roundtrip.rs       # proptest
│       ├── locality.rs        # proptest: edit-locality and merge cleanliness
│       ├── yaml_subset.rs, yaml_emit.rs, parser_oracle.rs, parser_fuzz.rs   # parser/emitter, oracle, never-panics
│       ├── canonical_order.rs, comments.rs, containers.rs, attachment.rs, connectors.rs
│       ├── theme_cascade.rs, theme_extends.rs, theme_switch.rs, theme_builtin_pinned.rs, theme_builtin_slots.rs, theme_scoped.rs
│       ├── value_static.rs, error_catalogue.rs, version.rs, limits.rs, meta.rs, perf.rs, doc_coverage.rs
│       └── schema_drift.rs    # generated schema equals schemas/*.json
├── boxscape-cli/              # unchanged in this feature
├── boxscape-mcp/              # unchanged in this feature
└── xtask/                     # `cargo xtask schemas`, `cargo xtask docs` (later: metrics tables, icon bundles)

schemas/                       # generated JSON Schemas (committed)
examples/                      # conformance + doc examples (architecture, ERD, mind map, themed)
website/src/content/docs/format/   # format reference (generated pieces + concepts guide)
```

**Structure Decision**: Extend the existing workspace with one dev-tool crate (`xtask`, for reproducible generators). All format logic stays in `boxscape-core` (Principle II). The icon data crate (`boxscape-icons`) is created by feature 005.

## Documentation (INV-Q4)

- `website/src/content/docs/format/` (this feature): overview, first diagram, canonical form and git workflow, layout and containers (including coordinate space and units), styling and themes, connectors and anchors, versioning; generated reference: errors, schema, properties, value forms, anchors, themes, limits, metadata. Pages for tables/ERDs, callouts, mind maps, and icons/SVG arrive with features 003 to 005.
- `README.md`: format summary and link to the website.
- `examples/` doubles as documentation and is executed by the conformance suite so examples cannot rot.
- **Coverage test (INV-Q5)**: a test enumerates every property, enum value, value form, diagnostic code, theme token, and anchor from the generated schema and catalogues and fails if any lacks a reference entry and an example in `website/` / `examples/`. Reference pages are generated from the schema and catalogues where possible.
- `cargo xtask docs` links `boxscape-core`, so the reference is generated from the same code and catalogues the library uses (satisfying the constitution's "generated from the code" rule; the CLI help reference arrives with the CLI feature). The authoring-agent skill `.agents/skills/boxscape-format/` (T089) supports SC-005 and is distilled from these docs.
- Each increment's tasks include its documentation task; increment 8 consolidates.

## Complexity Tracking

| Deviation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Hand-written YAML-subset parser/emitter | Needs comment preservation, node spans, specific rejections, and zero implicit typing (R1) | No maintained serde YAML crate offers comments+spans+subset enforcement (`serde_yaml` deprecated, others lossy) |
| Extra crate `xtask` | Reproducible generation of the schemas | Manual generation would drift from the model (INV-C1) |

## Open Decisions for the User

1. ~~Scope split~~ **Decided**: 001 is the format core; 002 to 005 follow.
2. ~~INV-M5 amendment~~ **Applied** (commit `ff34083`).
3. **Element ordering model** (R7): maps keyed by id with explicit `order`/`z`, versus authored sequence order. Chosen: maps + explicit properties (FR-003); costs some agent ergonomics.
4. ~~Branching~~ **Done**: spec commits moved to branch `001-diagram-file-format`; local `main` reset to `origin/main`.
5. Provisional constants in `contracts/algorithms.md` are confirmed during feature 002.

## Implementation notes

- **Version handling lives in the reader** (`model/from_node.rs`: the header parse and the unknown-property downgrade for newer minor versions), not in a separate `validate/version.rs` as task T078 names it. The behaviour is covered by `tests/version.rs`; the split was not worth a second module because the version decision must be made before any other property is read.
- **Executed error examples**: each diagnostic code this version raises has `examples/errors/<code>.invalid.yaml` (plus an optional `.setup.json`), run through `boxscape_core::error_example`, shared by `tests/error_catalogue.rs` and `cargo xtask docs`.
