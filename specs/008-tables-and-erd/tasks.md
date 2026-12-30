# Tasks: Tables and ERDs

Each task is test-first.

## Phase 1: Format (US1, US2)
- [ ] T001 Model, reader, canonical writer, schema for `table` and `entity` (`tests/table_format.rs`)
- [ ] T002 Validation: unknown/duplicate columns, attachments, limits (`tests/table_format.rs`)

## Phase 2: Geometry (US1)
- [ ] T003 Grid layout and published table geometry (`tests/geom_table.rs`)
- [ ] T004 Row and cell attachment (`tests/geom_table.rs`)

## Phase 3: Cardinality (US2, US3)
- [ ] T005 `cardinality` model, crow's-foot markers, UML labels (`tests/geom_cardinality.rs`)

## Phase 4: Rendering
- [ ] T006 Style parts, built-in theme defaults, PNG drawing, snapshots (FR-004, FR-008)

## Phase 5: Documentation and skills
- [ ] T007 Examples, generated reference, website guide, README, contract amendments (FR-007)
- [ ] T008 New `draw-erd` skill; update `draw-diagram` and other affected skills (FR-007)
- [ ] T009 Quality gates and website build
