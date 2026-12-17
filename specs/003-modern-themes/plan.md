# Implementation Plan: Modern Built-in Themes

**Branch**: `003-modern-themes` | **Date**: 2026-12-17 | **Spec**: [spec.md](./spec.md)

## Summary

Replace the `light`, `dark` and `mono` built-ins with `boxscape/default@1` (the whole look: tokens plus rules that read only tokens) and three **token-only overrides**: `compact` (spacing, radii, type size), `vivid` and `night` (palette). The default theme is the implicit first layer of every theme stack, so the engine's baseline equals the default look. A new connector style property `route.radius` rounds orthogonal bends; the resolver publishes derived per-bend data (trim points and control point of a quadratic Bézier) beside the unchanged polyline. A deterministic **token listing** lets agents enumerate every token (name, kind, resolved value, purpose, origin). Gradients (P3) are planned last and may be split into their own feature.

Design decisions and rejected alternatives: [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV 1.85.

**Primary Dependencies**: none added.

**Storage**: N/A. Built-in themes are YAML text embedded in the library (as today).

**Testing**: unit tests; conformance fixtures with hand-derived expected output (rounded-bend fixtures, and the existing 002 fixtures kept green); an independent oracle for bend trim points and Bézier points; pinned-hash test for built-in text; contrast test (WCAG ratio computed in test code only); token-catalogue coverage test; override-purity test (an override defines only tokens of its own namespaces); executed examples for every documented theme and token.

**Target Platform**: as 001/002; results byte-identical across OSes.

**Project Type**: library change (`boxscape-core`), `xtask` generator changes, docs, examples. No CLI or MCP surface.

**Performance Goals**: no measurable change; the 5,000-element release perf test must still pass.

**Constraints**: integer fixed-point only (`Num` thousandths, `i128` intermediates); no floats in core; no panics in non-test code.

**Scale/Scope**: 4 built-in theme files, 1 new style property, 1 new geometry field, 1 new diagnostic code, 1 library function (token listing), updates to about 60 example, fixture and test files, generated reference pages, 3 website guides.

## Constitution Check

| Principle / invariant | Status | Notes |
|---|---|---|
| I. Agent-first | ✅ | Token listing gives agents the palette; retired-theme error names the replacement; all diagnostics coded with hint. |
| II. One core, thin frontends | ✅ | Listing and rounding live in `boxscape-core`; frontends later. |
| III. Deterministic and pure | ✅ | Integer maths; sorted listing; no I/O. |
| IV. Test-first | ✅ | Each task group starts with a failing test or fixture. |
| V. Contracts versioned | ✅ | New built-ins `@1`; resolved-geometry result gains an optional field that is absent when unused (schema version stays `"1"`, checked by SC-003); schemas regenerated. |
| VI. Bounded resources | ✅ | Rounding adds O(bends) work per connector; `limit.work` covers it. |
| VII. Simplicity | ✅ | No new composition mechanism; overrides are plain themes; implicit default base is one line in theme resolution. |
| VIII. Exhaustive docs | ✅ | Reference pages generated from the catalogue; every token and the new property has an executed example. |

Re-check after design: no violations.

## Project Structure

### Documentation (this feature)

```text
specs/003-modern-themes/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── builtin-themes.md
│   ├── connector-rounding.md
│   └── token-listing.md
└── tasks.md            # by $speckit-tasks
```

### Source Code

```text
crates/boxscape-core/src/theme/
├── builtin/{default,compact,vivid,night}.theme.yaml   # new; light/dark/mono deleted
├── catalogue.rs      # new: token purposes and the listing
├── extends.rs        # BUILTIN list; implicit default base; retired-theme diagnostic
├── style.rs          # property `route.radius`
└── tokens.rs         # no new namespace (radius.* already allowed)
crates/boxscape-core/src/geom/
├── corners.rs        # new: trim points, clamping, control point
├── result.rs         # ConnectorGeometry.corners (omitted when empty)
└── layout/connect.rs # call corners after hops are known
crates/boxscape-core/src/diag.rs     # `ref.retired_theme`
crates/boxscape-core/tests/          # new + updated tests
crates/xtask/src/docs.rs             # theme/token/corners reference
examples/themes/                     # one example per built-in and per palette token use
examples/geometry/                   # plain.theme.yaml + rounded-bend fixtures
schemas/                             # regenerated
website/src/content/docs/format/     # styling guide, new "themes" guide, connectors guide
```

**Structure Decision**: all logic in `boxscape-core`; generators in `xtask`; examples shared by tests and docs, as in 001 and 002.

## Phases (inputs to tasks.md)

1. **Foundations (tests first)**: `route.radius` property and token checks; `ref.retired_theme` code; implicit default base; new built-ins replace old ones; delete old files; pinned-hash test updated.
2. **Migration**: update every example, conformance case, test and expected diagnostics that named a retired theme or relied on a bare baseline; add `examples/geometry/plain.theme.yaml` and wire the geometry fixtures to it so their hand derivations stay valid (SC-003).
3. **US2 rounding**: contract, oracle, fixtures, `corners.rs`, result field, docs.
4. **US7 token listing**: catalogue, listing function, coverage test, generated reference.
5. **US1/3/4 themes**: palette, spacing, overrides, contrast and purity tests, examples, mock-up parity check against `plan`'s reference values.
6. **US5 polish**: grep docs for retired names, README, AGENTS.md, skills, website, schemas, drift checks.
7. **US6 gradients (P3, optional)**: sketched in research R8; split into feature 004 unless trivial after phases 1 to 6.

## Complexity Tracking

None. Two things look like extra machinery but are not: the implicit base is a single early `include` call, and the catalogue is one static table that replaces what would otherwise be a new `describe:` field in the theme format.

## Visual verification of 003

Extend the existing conformance suite with test-only SVG previews of resolved geometry and effective styles. Compare exact vector images against reviewed files, including missing and stale images. Write candidates only on explicit request outside the baselines. Reuse the theme resolver, escape text, restrict paint values and use fixed-point coordinates (INV-D1, INV-S3, INV-Q4). No new dependency, product renderer, CLI, MCP or format change. Browser font rasterization is outside this comparison.
