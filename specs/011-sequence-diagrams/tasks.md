# Tasks: Sequence Diagrams (011)

- [x] T001 Failing tests: reading, canonical form, diagnostics, layout
- [x] T002 Model, reader, canonical form, schema
- [x] T003 Validation and diagnostic codes with examples
- [x] T004 Layout and geometry
- [x] T005 Theme parts and rendering
- [x] T006 Examples, snapshots, documentation, new `draw-sequence-diagram` skill

## Review

Stress and edge-case testing after T006. Fixed, with regressions in
`crates/boxscape-core/tests/sequence.rs`: suggestions for unknown participants took 20 s on a
200 KB file (now only the first 20 get one); a participant could create itself; a participant
created in an `else` branch was reported as not created afterwards. Copying state for branches is
now charged to the work budget.
