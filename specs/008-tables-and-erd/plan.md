# Implementation Plan: Tables and ERDs

**Spec**: [spec.md](spec.md) | **Contract**: [contracts/format.md](contracts/format.md)

## Approach

A table is a **leaf element** with its own internal grid layout, not a synthetic container. This keeps the
container layout engine unchanged and gives rows and cells exact rectangles.

- **Model** (`model/table.rs`): `Body::Table` and `Body::Entity`. Both lower to one grid (title, header,
  rows of cells) so layout and rendering are written once.
- **Layout** (`geom/layout/table.rs`): column widths (fixed, fit, fill), row height = tallest cell. Geometry
  is published as `ElementGeometry.table`.
- **Connectors**: row and cell targets reuse the slot-target path with a `rows.<id>` / `cells.<r>.<c>` key.
- **Cardinality**: four new markers for crow's-foot; UML multiplicity is published as connector labels.
- **Style**: new selector parts `row`, `cell`, `key` (and `header`); defaults in the built-in theme.
- **Frontends**: no changes; CLI and MCP already render through `render::png`.

## Constitution check

Test-first (IV), one core (II), deterministic fixed-point layout (III), bounded input (VI, rows and cells
count toward `limit.elements`), docs and skills in the same change (VIII, IX). No new dependencies.

## Contract amendments

- 001 `yaml-subset.md`: table rows keep authored order (not sorted by id).
- 001 `data-model.md`: row and column ids are scoped to their table.
