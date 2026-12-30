# Feature Specification: Tables and Entity-Relationship Diagrams

**Feature Branch**: `claude/tender-wright-ng8e9p`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Implement the diagram types that were listed but left out of the initial implementation." This is the first of three: tables and ERDs (planned as "003" in the 001 roadmap), then callouts and annotations ("004"), then mind maps, icons and custom SVG ("005").

This feature delivers requirements FR-020c (entity and table selectors), FR-031 to FR-033a and User Story 6 of `specs/001-diagram-file-format/spec.md`. Those requirements stay normative; this document scopes them and adds what was left to planning.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Draw a table (Priority: P1)

An agent describes columns, a header and rows, and gets a rendered table sized to its content.

**Why this priority**: Every other story builds on table geometry.

**Independent Test**: Render a three-column table with a header; check the reported cell boxes and the image.

**Acceptance Scenarios**:

1. **Given** columns with fixed, fit and fill widths, **When** resolved, **Then** widths follow those rules and each row is as tall as its tallest cell.
2. **Given** a cell with a badge, **When** rendered, **Then** the badge appears beside the text and the cell is sized to hold both.
3. **Given** a row that names an unknown column, **When** validated, **Then** the error names the row and the column.

### User Story 2 - Draw an ERD (Priority: P1)

An agent describes entities with typed columns and key markers, and relationships attached to specific rows, with cardinality on both ends.

**Why this priority**: This is the diagram type users are missing.

**Independent Test**: Two entities and a one-to-many relationship from a primary-key row to a foreign-key row; both ends land on those rows with the right end markers.

**Acceptance Scenarios**:

1. **Given** a connector from `users.rows.id` to `orders.rows.user_id`, **When** resolved, **Then** each end attaches to the side of the row facing the other end, at its vertical middle.
2. **Given** cardinality on both ends, **When** rendered, **Then** crow's-foot markers show zero-or-one, exactly-one, zero-or-many or one-or-many correctly.
3. **Given** duplicate column names or a reference to a missing column, **When** validated, **Then** all problems are reported at once with locations and hints.

### User Story 3 - Switch notation (Priority: P2)

The same document renders as crow's-foot or as UML multiplicity labels, chosen per connector or by theme.

**Why this priority**: Needed for UML-style audiences, but the diagram is useful without it.

**Independent Test**: Change only the notation setting; geometry of entities is unchanged and end decorations differ.

**Acceptance Scenarios**:

1. **Given** UML notation, **When** rendered, **Then** ends show `0..1`, `1`, `0..*` or `1..*` and no crow's-foot markers.

### Edge Cases

- A table with no rows (header only) is valid; a table with no columns is an error.
- A self-referencing relationship (a row to another row of the same entity).
- A row attachment on a side that faces away from the other end (author-chosen `left`/`right` wins).
- Very long cell text wraps in fixed columns and widens fit columns.
- A fill column in a table with no set width.
- Tables with very many rows or cells must hit a documented limit, not hang.
- Cell text with markup-like characters is shown literally.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The format MUST provide `table` and `entity` element types satisfying 001 FR-031, FR-031a and FR-032, placeable and sizeable like other elements, including inside containers.
- **FR-002**: Rows and cells MUST be individually addressable for styling and connector attachment (001 FR-031a); entities address rows by column name.
- **FR-003**: Connectors MUST support cardinality per end and both notations (001 FR-033, FR-033a).
- **FR-004**: Themes and style rules MUST be able to target tables, entities, headers, rows and key markers (001 FR-020c), and built-in themes MUST give readable defaults so an ERD needs no inline styling.
- **FR-005**: Validation MUST report every table and relationship problem in one pass with stable codes and hints.
- **FR-006**: The additions are additive within format version 0.1 (the format is in development; earlier features did the same). Every existing document MUST keep validating and resolving identically.
- **FR-007**: Documentation, examples and shipped skills (including a new `draw-erd` skill) MUST be updated in the same change.
- **FR-008**: CLI and MCP MUST render tables and entities identically.
- **FR-009**: Resource limits MUST cover columns, rows and cells.
- **FR-010**: Tables and entities without a size MUST share a width by default, and entities their column positions; styles MUST be able to opt out or form groups.
- **FR-011**: Tables and entities MUST have a default maximum width, from a theme token, above which text wraps, taking space from the least important columns first.
- **FR-013**: Entities MUST have their own default look and behavior, distinct from plain tables and overridable by styles.
- **FR-012**: Width limits and column behavior (width rule, alignment, wrap order, minimum and maximum) MUST be settable through cascading styles.

### Key Entities

- **Table**: ordered columns (width rule, alignment), optional header, rows of cells.
- **Cell**: text, optionally one badge (icons arrive with the icon feature).
- **Entity**: a table whose columns are named and typed, with key markers, nullability and optional references.
- **Relationship**: a connector between entities or rows with cardinality at each end.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A five-entity ERD with six relationships can be authored with no coordinates and no inline styling, and validates and renders with zero diagnostics.
- **SC-002**: Identical input produces identical geometry and image bytes across runs and platforms.
- **SC-003**: Every new element property and diagnostic code has a reference entry and an executed example.

## Assumptions

- Cell icons (001 FR-031a) are deferred to the icons feature; badges ship now.
- Merged cells, nested elements in cells and Chen notation stay out of scope.
- Automatic arrangement of entities and obstacle-avoiding routing stay out of scope; authors use containers and route controls.
- A `references` declaration on a column does not draw a relationship by itself.
- Sequence diagrams, charts and UML-specific notation are not part of this work.
