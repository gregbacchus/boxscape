# Specification Quality Checklist: Modern Built-in Themes

**Purpose**: Validate specification completeness and quality before planning
**Created**: 2026-12-17
**Feature**: [spec.md](../spec.md)

## Content Quality

- [X] No implementation details (languages, frameworks, APIs)
- [X] Focused on user value
- [X] Written for non-technical stakeholders (as far as a file-format feature allows)
- [X] All mandatory sections completed

## Requirement Completeness

- [X] No [NEEDS CLARIFICATION] markers remain
- [X] Requirements are testable and unambiguous
- [X] Success criteria are measurable
- [X] Success criteria are technology-agnostic
- [X] All acceptance scenarios are defined
- [X] Edge cases are identified
- [X] Scope is clearly bounded
- [X] Dependencies and assumptions identified

## Feature Readiness

- [X] All functional requirements have clear acceptance criteria
- [X] User scenarios cover primary flows
- [X] Feature meets measurable outcomes defined in Success Criteria
- [X] No implementation details leak into specification

## Notes

- Open for planning (not blockers): exact property and error-code names.

## Quickstart results (T042)

| Step | Result |
|---|---|
| 1 Default look | `theme_builtin_look` passes (4 tests). Quickstart names `examples/themes/default-look.boxscape.yaml`; the test builds the document inline instead and no such file exists. |
| 2 Stack | `theme_stack` passes (7). Compact area is 0.376 of default (research R10). |
| 3 Palette | `theme_palette` passes (blue `#dbeafe`, vivid `#2563eb`, night `#1e3a5f`). |
| 4 Rounding | `geom_conformance` and `geom_rounding_oracle` pass; radius 0 fixtures unchanged. |
| 5 Token listing | `token_listing` passes (6), including the vivid origin. |
| 6 Retired | `theme_retired` passes. |
| 7 Contrast and purity | `theme_contrast`, `theme_overrides_pure` pass. Text on grey is not required for vivid (research R9a). |
| 8 Stale names | Only the retirement diagnostic, its docs and tests, the migration note and historical 001 task text match. |
| 9 Gates | fmt, clippy `-D warnings`, `cargo test --workspace --all-features`, `cargo doc` with `-D warnings`, `cargo xtask docs` and `schemas` (no drift), website build and release perf tests (`geom_perf`, `perf`) pass. `cargo deny check` passes. `cargo audit` is not installed here and was not run. |
