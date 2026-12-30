# Tasks: Tables and ERDs

Each task is test-first.

## Phase 1: Format (US1, US2)
- [x] T001 Model, reader, canonical writer, schema for `table` and `entity` (`tests/table_format.rs`)
- [x] T002 Validation: unknown/duplicate columns, attachments, limits (`tests/table_format.rs`)

## Phase 2: Geometry (US1)
- [x] T003 Grid layout and published table geometry (`tests/geom_table.rs`)
- [x] T004 Row and cell attachment (`tests/geom_table.rs`)

## Phase 3: Cardinality (US2, US3)
- [x] T005 `cardinality` model, crow's-foot markers, UML labels (`tests/geom_cardinality.rs`)

## Phase 4: Rendering
- [x] T006 Style parts, built-in theme defaults, PNG drawing, snapshots (FR-004, FR-008)

## Phase 5: Documentation and skills
- [x] T007 Examples, generated reference, website guide, README, contract amendments (FR-007)
- [x] T008 New `draw-erd` skill; update `draw-diagram` and other affected skills (FR-007)
- [x] T009 Quality gates and website build

## Phase 6: Feedback (widths and column behavior)
- [x] T010 Shared widths and aligned entity columns (FR-010)
- [x] T011 Default maximum width and wrap order (FR-011)
- [x] T012 Cascading `max-width`, `width.share` and `::column` styles; docs, example, skill (FR-012, FR-007)
- [x] T013 `wrap.chars` column style; no monospace types by default (FR-012, FR-013)
