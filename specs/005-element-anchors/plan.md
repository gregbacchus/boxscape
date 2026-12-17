# Implementation Plan: Element Anchors and Default Sizing

**Branch**: `005-element-anchors` | **Date**: 2026-12-18 | **Spec**: [spec.md](./spec.md)

## Summary

Four coordinated changes to the format, delivered as ordered phases so every phase leaves the build green:

1. **en-US spelling** across the whole project (mechanical rename plus guard test plus old-spelling hints), `AGENTS.md` rule already added.
2. **Built-in themes collapsed to one version each** (`@1`), blue default fill and the new `size.box.*` tokens (`size` token namespace).
3. **Element anchor** (`anchor: [h, v]`, default center) and the new meaning of `at`, including no-`at` placement and relative sizes.
4. **Panning containers**: a container that is `fit` on an axis wraps the tight bounds of its content; resolved geometry publishes each container's local origin.

Design decisions and rejected alternatives: [research.md](./research.md). Behavioral contracts: [contracts/](./contracts/). Entities: [data-model.md](./data-model.md). Migration: [migration.md](./migration.md).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV as in `Cargo.toml`.

**Primary Dependencies**: none added.

**Storage**: N/A.

**Testing**: unit tests beside code; new conformance fixtures with hand-derived expected geometry (nine anchors, odd sizes, relative size, no-`at`, panning, box default tokens); proptest (round-trip with `anchor`, anchor point equals `at` for every combination, panning invariance); insta/PNG snapshots reviewed one by one; doc-coverage test extended (property, values, tokens, diagnostics); spelling guard test; schema drift.

**Target Platform**: as before; byte-identical results.

**Project Type**: library change (`boxscape-core`), `xtask` generators, docs/website, examples, tests. No CLI/MCP flag changes; CLI/MCP gain nothing new except through the core.

**Performance Goals**: no regression in the 5,000-element perf tests; panning adds O(children) per container per axis.

**Constraints**: integer thousandths only; no panics in non-test code; `layout.cycle` for unresolvable relative references in panning axes.

**Scale/Scope**: about 120 files touched by the spelling rename (mechanical), 6 built-in theme files → 4, 1 new property, 1 new token namespace, 1 new geometry field, 0 new diagnostic codes (reuse `layout.cycle`, `schema.bad_enum`, `schema.wrong_type`), about 20 examples and 11 container fixtures re-derived, 119 PNG snapshots reviewed.

## Constitution Check

| Principle / invariant | Status | Notes |
|---|---|---|
| I. Agent-first | ✅ | One vocabulary (`start|center|end`); diagnostics name the valid values and the en-US spelling; token listing shows the new tokens. |
| II. One core, thin frontends | ✅ | All logic in `boxscape-core`. |
| III. Deterministic and pure | ✅ | Integer rounding rule fixed (R2); no I/O. |
| IV. Test-first | ✅ | Every phase starts with failing tests/fixtures; the doc-coverage and spelling guard tests are the first reds. |
| V. Contracts versioned | ✅ | Pre-1.0 breaking change recorded in `migration.md`; schemas regenerated; result gains an additive field (`origin`), `schema_version` stays `"1"`. |
| VI. Bounded resources | ✅ | Panning adds no unbounded work; all evaluation stays under `limit.work`; cycles are diagnosed. |
| VII. Simplicity | ✅ | No new switch for panning, no new alignment property, no aliases for old spellings. |
| VIII. Exhaustive docs | ✅ | Reference entry plus executed example for `anchor`, each value, `size.*` tokens, panning, spelling; coverage test extended. |
| INV-M1 | ✅ | `anchor` and `size` written values preserved; defaults never written by serialisation. |
| INV-M2 | ✅ | Relative references in panning axes yield `layout.cycle` rather than failing late. |
| INV-M5 | ✅ | Auto-layout is unchanged for stack/flow/grid; explicit overlap is still permitted. |
| INV-Q5 | ✅ | Coverage test extended. |

Amendments to prior specs (recorded in migration): 001 `at` meaning and `anchors.md` terminology; 002 `layout.md` L2, L6, L10; 003 clarification "all unstyled boxes share one neutral pastel fill" (neutral → blue); 004 FR-004 "keep old pins available" (withdrawn). **No constitution change**; the invariants' text does not mention spelling or anchors beyond INV-Q5, which already requires the coverage.

## Project Structure

```text
specs/005-element-anchors/
  spec.md plan.md research.md data-model.md quickstart.md migration.md tasks.md
  contracts/ element-anchor.md panning.md default-size.md spelling.md
  checklists/ requirements.md format-docs.md …
```

Source changes (by crate):

```text
crates/boxscape-core/src/model/element.rs        Place enum; Element.anchor
crates/boxscape-core/src/model/from_node.rs      read `anchor`; known-property list; diagnostics
crates/boxscape-core/src/validate/…              anchor shape and values
crates/boxscape-core/src/yaml/…                  emit `anchor` in canonical order
crates/boxscape-core/src/geom/layout.rs          pos with anchor; none-mode origin; pan; size defaults; relative size
crates/boxscape-core/src/geom/result.rs          ElementGeometry.origin
crates/boxscape-core/src/theme/{tokens,catalogue,extends}.rs  `size` namespace and tokens; BASE; retirement hints
crates/boxscape-core/src/theme/builtin/*.yaml    four files
crates/boxscape-core/src/diag.rs                 old-spelling hint table
crates/xtask                                     docs generator entries; schemas
schemas/                                         regenerated
examples/ website/ README.md .agents/skills/boxscape-format  docs and examples
```

## Phases

- **Phase A, spelling (US0)**: red guard test and hint tests; mechanical rename; regenerate generated files; review diffs; green.
- **Phase B, themes and default size (US2)**: collapse versions; `size` namespace; defaults; blue; contrast; fixtures' `plain.theme.yaml` tokens; review snapshots.
- **Phase C, element anchor (US1, US4)**: model, parse, validate, canonical form, layout position, relative size, no-`at`; fixtures; add `anchor: [start, start]` to fixtures and examples that need old placement; proptests.
- **Phase D, panning (US3, US6)**: bounds, origin shift, geometry `origin`, relative-reference cycle diagnostics; fixtures re-derived; examples (`nested-cards`) migrated.
- **Phase E, docs and examples (Principle VIII)**: reference, guides, README, skill, migration note, doc-coverage test, website build, final snapshot review.
- **Phase F, convergence**: quality gates, schema drift, website build, speckit analyze, and a convergence pass against spec.

## Complexity Tracking

| Item | Why needed | Simpler alternative rejected because |
|---|---|---|
| Panning with origin outside the box | Owner's "put stuff anywhere" and low-diff editing | Never panning makes negative coordinates overflow |
| Relative-reference `layout.cycle` in panning axes | An implicit equation otherwise | Solving it would add a second layout pass and unclear results |
| Old-spelling hint table | FR-029: agents must be told the fix in one step | Aliases would break canonical uniqueness |
