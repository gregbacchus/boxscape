# Requirements Quality Checklist (pass 1): Element Anchors and Default Sizing

**Purpose**: unit tests for the requirements themselves (completeness, clarity, consistency, measurability) before tasks are generated.
**Created**: 2026-12-18 | **Feature**: [spec.md](../spec.md)

## Completeness
- [x] CHK001 Every element type that can be placed has an anchor rule (box, text, container). FR-001
- [x] CHK002 Is behavior specified for `anchor` on slot elements and connectors? → gap: spec silent (plan rejects it). **Fixed**: FR-039.
- [x] CHK003 Is the default for every element type stated? FR-002, FR-009, FR-011, FR-012
- [x] CHK004 Is it stated that CLI and MCP gain no new flags and only pick the change up through the core (INV-C5)? → gap. **Fixed**: Assumptions.
- [x] CHK005 Are diagnostics for wrong shape and unknown value specified, with hints? FR-019
- [x] CHK006 Is the ordering of canonical keys for `anchor` stated? → gap. **Fixed**: FR-021.
- [x] CHK007 Are old-spelling hints specified? FR-029
- [x] CHK008 Are connector anchor names (`centre` → `center`) in the spelling scope and is the doc term distinction required? → partly. **Fixed**: FR-028 names connector anchors; FR-023 requires both terms.

## Clarity
- [x] CHK009 Is "centered" defined precisely for odd sizes? FR-004
- [x] CHK010 Is "relative size" (size from a reference) defined when the anchor is not `start`? → gap in spec (research R2 has it). **Fixed**: FR-040.
- [x] CHK011 Is "pan" defined independent of implementation? FR-033, FR-035
- [x] CHK012 Does SC-004 ("one fewer calculation") have an objective test? → no. **Fixed**: reworded.
- [x] CHK013 Does `auto` mean the theme default or `fit` on a box axis? → ambiguous. **Fixed**: FR-010 states `auto` is `fit`.

## Consistency
- [x] CHK014 Do FR-017 (single `@1`) and the Clarifications agree? yes.
- [x] CHK015 US6 scenario 3 (tight bounds far from origin) vs FR-033 for in-flow children (which start at origin). → consistent but unstated. **Fixed**: FR-033 wording.
- [x] CHK016 US5 and SC-003 reference migration lists; FR-026/FR-032 cover them. consistent.
- [x] CHK017 Overview "Out of scope" matches the Clarifications (no new alignment property).

## Acceptance criteria quality and measurability
- [x] CHK018 Every user story has independent tests.
- [x] CHK019 Does the spec require the images to be reviewed individually, measurably (a list)? FR-027 + migration. ok.
- [x] CHK020 Is an upper bound for change blast radius stated (how many examples may change)? → not needed; migration lists them.

## Scenario and edge-case coverage
- [x] CHK021 Negative coordinates, odd sizes, nested containers, tokens override: covered.
- [x] CHK022 `min-size`/`max-size` with a panning container: → gap. **Fixed**: edge case added.
- [x] CHK023 Empty container under panning: → gap. **Fixed**: edge case added.

## Non-functional and traceability
- [x] CHK024 Determinism (INV-D1), limits (INV-S1) referenced.
- [x] CHK025 Does the spec reference the invariants it must preserve (INV-M2, INV-M5)? → gap. **Fixed**: FR-041.
