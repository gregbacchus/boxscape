# Requirements Quality Checklist (pass 2): Element Anchors and Default Sizing

**Purpose**: second unit-test pass over the revised spec, plan and contracts.
**Created**: 2026-12-18 | **Feature**: [spec.md](../spec.md)

## Completeness
- [x] CHK101 Every relative-reference case on a panning axis (sibling, descendant, container, ancestor, outside) has a stated outcome. FR-036, contract P4
- [x] CHK102 Is the outcome of `min-size`/`max-size` and an empty container on a panning axis stated? Edge cases
- [x] CHK103 Is the format header version policy stated? Third-pass clarification, R13
- [x] CHK104 Is the `fit`-valued token behavior in `size` stated? Third-pass clarification, D4
- [x] CHK105 Are the CLI/MCP help and descriptions covered by a task? T035a
- [x] CHK106 Is the effect on `max-width` of a box with a fixed default width stated? → gap. **Fixed**: contract D3.
- [x] CHK107 Is the effect on connector label positions and connector waypoints inside panning containers stated? → covered in research R4 only. **Fixed**: contract P7.

## Clarity
- [x] CHK108 Are all "top-left" meanings of the old `at` replaced by `[start, start]` wording? Reworded.
- [x] CHK109 Is "tight bounds" unambiguous for mixed in-flow and explicit children? Contract P2
- [x] CHK110 Are rounding examples given for center with an odd thousandth? → gap. **Fixed**: contract A2 example.

## Consistency
- [x] CHK111 FR-017 (no `@2` anywhere) vs the migration note mentioning `@2`: exception stated.
- [x] CHK112 Plan "0 new diagnostic codes" vs contracts: consistent (reuse).
- [x] CHK113 Task order vs build-green rule: T021/T023 and T028/T029 are single commits.

## Measurability and traceability
- [x] CHK114 Every SC maps to a task or test: SC-001 T020, SC-002 T012, SC-003 T015/T037, SC-004 T034, SC-005 T032, SC-006 T020/proptest, SC-007 T026/T027, SC-008 T040.
- [x] CHK115 Every invariant named in FR-041 appears in a test task.

## Edge cases and risk
- [x] CHK116 What happens to existing diagrams where the diagram root has children without `at` and a centered default would place them across negative coordinates? → behavior defined (canvas wraps, negative allowed) but not exemplified. **Fixed**: example `anchor-no-at` in T023/T034.
- [x] CHK117 Does the PNG renderer need changes for negative coordinates or origin? It consumes resolved geometry; covered by the visual test.
