# Implementation Plan: Diagram File Format

**Branch**: `001-diagram-file-format` (spec directory; work currently on local `main`, see Open Decisions) | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

## Summary

Deliver the boxscape diagram **file format** as library code and contracts in `boxscape-core`: a restricted-YAML parser and canonical writer, a typed model, reference/semantic validation with a coded diagnostics catalogue, a generated JSON Schema, themes and the cascade, and conformance fixtures. Approach: hand-written subset parser (comments and spans preserved) → typed `serde`/`schemars` model → validator → canonical writer; deterministic decimal fixed-point numerics; external content injected through a `Resolver` trait so the core stays pure.

### What ships in this feature, and what is the cut line

The spec defines many *fully specified algorithms* (text measurement, container layout, default route, jumps, mind-map layout, callout auto-placement). Success criteria SC-009 and SC-011 require independent implementations to agree on geometry, which cannot be verified without a **reference geometry resolver**. The work is therefore staged by user story so the first increments are useful alone:

| Inc. | Delivers | Stories | Notes |
|---|---|---|---|
| **1 Foundation** | YAML subset parser/emitter, canonical form, model for boxes/text/containers (data only)/connectors (data only), value-form grammar, IDs, header metadata, `Limits`, diagnostics type | US1, US2 | Edit-locality + round-trip + merge tests (SC-001..003) |
| **2 Validation & schema** | Reference/uniqueness/structure validation, error catalogue, generated JSON Schema in `schemas/` + drift test, version handling, safe SVG check | US9 (and US1 validation) | SC-005 (agent trials via fixtures), SC-006, SC-010 |
| **3 Themes** | Rule language, cascade, tokens, `extends`, built-in light/dark/mono themes, scoped stylesheets, slot layouts as data | US3 | SC-004 |
| **— cut line —** | *Increments 1–3 already deliver a usable, validated, diff-friendly format with theming.* | | |
| **4 Geometry core** | Fixed-point `Len`, text metrics tables, container layout, anchors catalogue, default elbow route, jumps, overflow rules | US4, US5 | SC-007, SC-009, SC-011 start here |
| **5 ERD & tables** | Table/entity layout, row anchors, cardinality notations, end-marker catalogue data | US6 | |
| **6 Annotations** | Callouts/notes/markers/legend, leader routes, auto-placement | US10 | |
| **7 Mind maps & icons/SVG** | Mind map layout, icon libraries crate, custom SVG anchors | US7, US8 | |
| **8 Docs & fixtures** | Website format reference, README, worked examples, conformance suite | all (FR-041) | Documentation is part of done on every increment; increment 8 is the final consolidation |

**Recommendation (see Open Decisions)**: ship increments 1–3 as this feature's first milestone and consider moving 4–7 (geometry resolution and the four advanced element families) into follow-on features under this spec's contracts, because the spec's own Assumptions placed layout solving out of scope while SC-011 and FR-016 require a reference resolver. Nothing in increments 1–3 depends on 4–7.

## Technical Context

**Language/Version**: Rust (stable, edition 2024, pinned in `rust-toolchain.toml`; MSRV 1.85)

**Primary Dependencies**: `serde`, `serde_json` (diagnostics, schema), `schemars` 1.x (schema generation), `thiserror`, `libm` (deterministic trig/sqrt). Dev: `insta`, `proptest`, `saphyr-parser` (YAML oracle). Separate data crate `boxscape-icons` (features `lucide`, `simple-icons`, `devicon`). No YAML runtime dependency (research R1).

**Storage**: Files on disk are loaded at the edges (CLI/MCP, later features); the core takes bytes/strings plus a `Resolver`. N/A in core.

**Testing**: `cargo test` with unit tests, `proptest` properties (round-trip, edit-locality, parser never panics, merge cleanliness), `insta` snapshots (diagnostics, canonical output, resolved geometry), conformance fixtures in `examples/` and `crates/boxscape-core/tests/conformance/`; YAML-oracle cross-check; `libm` golden values in a CI OS matrix.

**Target Platform**: Linux, macOS, Windows (x86-64, ARM64); results identical across them.

**Project Type**: Library crate (`boxscape-core`) in an existing Cargo workspace, plus `boxscape-icons` data crate and an `xtask` crate for generators (schemas, metrics tables); CLI/MCP are out of scope here.

**Performance Goals**: Parse + validate a 5 000-element document in < 2 s on a typical developer machine (SC-010); canonicalise the same in < 1 s.

**Constraints**: Pure core (no I/O, clock, env, RNG, network; INV-D2); `#![forbid(unsafe_code)]`; no `unwrap`/`expect`/`panic!` outside tests; resource limits per research R9; all geometry in decimal fixed-point; deterministic ordering everywhere.

**Scale/Scope**: Documents up to 4 MiB, 20 000 elements, nesting depth 32. 74 functional requirements, 10 user stories.

## Constitution Check

*GATE: passes with the items below; re-checked after Phase 1.*

| Principle / invariant | Status | Notes |
|---|---|---|
| I. Agent-first | ✅ | Stable diagnostic codes with hints, all errors in one pass, self-describing schema. |
| II. One core, thin frontends | ✅ | All logic in `boxscape-core`; CLI/MCP later. |
| III. Deterministic and pure | ✅ with design | Decimal fixed-point + `libm`; I/O through a `Resolver` trait (R3, R6). |
| IV. Test-first | ✅ | Tasks will be ordered failing-test-first; conformance fixtures defined before code. |
| V. Contracts versioned/generated | ✅ with design | JSON Schema is **generated** into `schemas/`, drift-tested in CI; `contracts/` holds prose only (no second schema). Add the schema-drift CI step (currently a TODO in `ci.yml`). |
| VI. Untrusted input | ✅ | Hand-written parser is fuzz-tested; `Limits` enforced in lexer/validator; SVG sanitised. |
| VII. Simplicity | ⚠ justified | Custom parser, extra crates: see Complexity Tracking. |
| INV-D1/D2/D3 | ✅ | See above; ordered maps only; no hash iteration into output. |
| INV-M1 round-trip, INV-M4 id uniqueness | ✅ | Property tests. |
| **INV-M5** "layout never overlaps nodes" | ⚠ **conflict** | The spec deliberately allows explicit overlap and overflowing children (FR-014a, FR-030h) and only warns. **Proposed amendment** (needs your approval, not yet applied): *"Auto-layout never overlaps sibling elements and never produces non-finite coordinates; explicitly positioned overlap is permitted and reported as a warning."* Until amended, increment 4 cannot claim INV-M5 compliance. |
| INV-C1 schema drift | ✅ | New CI step and a test comparing generated schema to `schemas/`. |
| INV-C2/C3 errors, schema_version | ✅ | Catalogue in `contracts/errors.md`; diagnostics JSON carries `schema_version` when serialised by frontends. |
| INV-S1..S3 | ✅ | Limits, parser no-panic, SVG/URL safety, escaping contract in metadata-embedding. |
| INV-Q4 docs with change | ⚠ planned | Each increment updates README and a `website/` page; see Documentation below. |

**Post-design re-check**: no new violations introduced by Phase 1 design; INV-M5 amendment remains the only open governance item.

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
│   │   ├── schema.rs          # schema generation entry point
│   │   └── geom/              # increments 4+: text metrics, layout, anchors, route, jumps, mindmap, callouts
│   └── tests/
│       ├── conformance/       # fixture-driven: input → canonical + diagnostics + geometry snapshots
│       ├── roundtrip.rs       # proptest
│       ├── locality.rs        # proptest: edit-locality and merge cleanliness
│       ├── parser_fuzz.rs     # proptest: never panics, oracle comparison
│       └── schema_drift.rs    # generated schema equals schemas/*.json
├── boxscape-icons/            # data crate; features: lucide (default), simple-icons, devicon
├── boxscape-cli/              # unchanged in this feature
├── boxscape-mcp/              # unchanged in this feature
└── xtask/                     # `cargo xtask schemas`, `cargo xtask metrics` (generators)

schemas/                       # generated JSON Schemas (committed)
examples/                      # conformance + doc examples (architecture, ERD, mind map, themed)
website/src/content/docs/format/   # format reference (generated pieces + concepts guide)
NOTICE                         # font and icon licences, trademark disclaimer
```

**Structure Decision**: Extend the existing workspace with one data crate (`boxscape-icons`, to keep large asset data and its licences out of core) and one dev-tool crate (`xtask`, for reproducible generators). All format logic stays in `boxscape-core` (Principle II).

## Documentation (INV-Q4)

- `website/src/content/docs/format/`: overview, writing your first diagram, layout and containers, styling and themes, connectors and anchors, tables and ERDs, callouts, mind maps, icons and SVG, error codes (generated from the catalogue), JSON Schema reference (generated).
- `README.md`: format summary and link to the website.
- `examples/` doubles as documentation and is executed by the conformance suite so examples cannot rot.
- **Coverage test (INV-Q5)**: a test enumerates every property, enum value, value form, diagnostic code, theme token, and anchor from the generated schema and catalogues and fails if any lacks a reference entry and an example in `website/` / `examples/`. Reference pages are generated from the schema and catalogues where possible.
- Each increment's tasks include its documentation task; increment 8 consolidates.

## Complexity Tracking

| Deviation | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| Hand-written YAML-subset parser/emitter | Needs comment preservation, node spans, specific rejections, and zero implicit typing (R1) | No maintained serde YAML crate offers comments+spans+subset enforcement (`serde_yaml` deprecated, others lossy) |
| Extra crate `boxscape-icons` | Thousands of SVGs and three licences; must stay out of core (INV-D2, size) | Embedding in core bloats the pure core and mixes licences |
| Extra crate `xtask` | Reproducible generation of schemas and metric tables | Manual generation would drift from the model (INV-C1) |
| Decimal fixed-point numerics | Exact authored decimals and cross-platform identical output (R3) | `f64` varies across platforms; binary fixed-point cannot represent 0.1 |

## Open Decisions for the User

1. **Scope split**: keep increments 4–7 (geometry resolution, ERD, annotations, mind maps/icons) in this feature, or split them into follow-on features after increments 1–3? (Recommended: split.)
2. **INV-M5 amendment** as proposed above.
3. **Element ordering model** (R7): maps keyed by id with explicit `order`/`z` versus authored sequence order. Chosen: maps + explicit properties, to satisfy FR-003; costs some agent ergonomics.
4. **Branching**: all spec commits are on local `main`; AGENTS.md calls for a `001-diagram-file-format` branch. Moving commits there rewrites local `main`; needs your go-ahead.
5. Provisional constants in `contracts/algorithms.md` (stubs, gaps, steps, spacing) to confirm.
