# Contracts: Diagram File Format

These documents are the **normative prose contracts** for the format. They describe grammar, semantics, and algorithms that cannot be expressed in JSON Schema. They are not the machine-readable schema.

**Authority rule (Constitution Principle V, INV-C1)**: the JSON Schema is **generated from the Rust model** into `schemas/` and committed; there is deliberately no hand-written schema in this directory. Where this prose and the generated schema disagree on structure, the generated schema wins and the prose is corrected in the same change. Where they disagree on semantics (resolution, algorithms), the prose wins and the code is fixed.

| Contract | Covers | Spec | Delivered by |
|---|---|---|---|
| [yaml-subset.md](yaml-subset.md) | Restricted YAML subset, canonical form, comments | FR-001..006 | 001 |
| [value-forms.md](value-forms.md) | Fixed / percent / relative / end-relative grammar, numbers, units | FR-011a..d | 001 (grammar, static checks); 002 (resolution) |
| [theme-rules.md](theme-rules.md) | Rule language, selectors, tokens, cascade, built-in themes | FR-017..021 | 001 |
| [anchors.md](anchors.md) | Per-shape anchor catalogue, fractions, attachment grammar | FR-023..025b, FR-030j | 001 (names, syntax); 002 (geometry); 003/004/005 (table, container-slot, svg extensions) |
| [algorithms.md](algorithms.md) | Text measurement, container layout, default route, jumps, mind map, callout auto-place | FR-012..016b, 027a, 028a, 034a, 030i | 002 (A1–A4, A7); 004 (A6); 005 (A5) |
| [errors.md](errors.md) | Diagnostic shape and code catalogue | FR-038, INV-C2 | 001; each later feature adds codes |
| [metadata-embedding.md](metadata-embedding.md) | Header metadata fields renderers embed in output | FR-007b | 001 (field definitions) |

Conformance fixtures live in `examples/` and `crates/boxscape-core/tests/conformance/` (FR-041).
