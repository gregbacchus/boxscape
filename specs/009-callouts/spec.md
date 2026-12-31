# Feature Specification: Callouts and Annotations

**Feature Branch**: `009-callouts`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Start on the next feature." This is the second of the diagram types left out of the initial implementation (planned as "004" in the 001 roadmap), after tables and ERDs (008).

This feature delivers FR-030a to FR-030j and User Story 10 of `specs/001-diagram-file-format/spec.md`. This document scopes and orders them, adds the defaults learned from 008 (consistent sizes, wrapping, behavior set by cascading styles), and replaces them where they differ:

- Callouts are a top-level `callouts:` section, not an element type. They are resolved after everything else, so they cannot move anything (replaces the container placement of FR-030e).
- Automatic placement is what happens when `at` is absent; there is no `place:` property (replaces the opt-in of FR-030h).
- Connectors, labels and earlier lead-lines are obstacles too (replaces 001 algorithm A6).
- `markers:` and `legend:` are top-level too; the legend is not an element and is placed below the diagram unless `at` is given. Restricting a legend to a group of markers (FR-030g) is deferred.
- Lead-lines are straight. Elbow lead-lines and an end style at the callout (FR-030c) are deferred.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Point a note at something (Priority: P1)

An agent adds a short explanation in free space, tied by a lead-line to an element, an anchor, a table row, a spot on a connector or a point.

**Why this priority**: This is the feature; everything else refines it.

**Independent Test**: A callout on a box and one on a connector's midpoint; move the targets and the lead-lines follow while the callouts stay put.

**Acceptance Scenarios**:

1. **Given** a callout with a target, **When** the target moves, **Then** the lead-line end follows it.
2. **Given** a note with no target, **When** rendered, **Then** it is a styled text block.
3. **Given** a target that does not exist, **When** validated, **Then** the error names the callout and the target.
4. **Given** several callouts with no size, **When** rendered, **Then** each fits its text and long text wraps.

### User Story 2 - Let boxscape place it (Priority: P1)

An agent gives a target and no coordinates, asks for automatic placement, and gets a callout that overlaps nothing.

**Why this priority**: The primary users are agents, which place things by hand badly. Without this, each callout needs trial and error with coordinates.

**Independent Test**: Three auto-placed callouts on a dense diagram land in free space, identically on every run, and nothing else moves.

**Acceptance Scenarios**:

1. **Given** a callout with no `at`, **When** resolved, **Then** it overlaps no element, connector, text or other callout.
2. **Given** no free position, **When** resolved, **Then** the first candidate is used with a warning.
3. **Given** an explicitly placed callout that overlaps something, **When** validated, **Then** a warning says what it overlaps.

### User Story 3 - Numbered markers and a legend (Priority: P2)

An agent tags spots with numbers and lists the longer explanations in one legend.

**Why this priority**: Useful on busy diagrams, but callouts already cover the need.

**Independent Test**: Three markers and their notes produce a legend in marker order.

**Acceptance Scenarios**:

1. **Given** markers and notes with matching numbers and a legend, **When** rendered, **Then** the legend lists them in order and the notes are not drawn twice.
2. **Given** a duplicate or unmatched number, **When** validated, **Then** it is reported as a warning.

### Edge Cases

- A callout targeting itself, or positioned relative to something that depends on it: reported as a cycle.
- A callout inside a container: it never changes how the container lays out its other children.
- A lead-line that would cross text or another callout.
- A target on a connector that has no route because of an earlier error.
- The canvas grows to include callouts placed outside the diagram.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The format MUST provide `callout` (a note is a callout without a target) per 001 FR-030a and FR-030f.
- **FR-002**: Targets MUST cover element, anchor, row or cell, fraction along a connector, and free point (001 FR-030b).
- **FR-003**: Lead-lines MUST be straight, with a settable end marker and color at the target.
- **FR-004**: Callouts MUST NOT affect container layout (001 FR-030e).
- **FR-005**: Placement MUST be explicit (`at`) or, when `at` is absent, automatic with a fully specified deterministic algorithm.
- **FR-006**: Callouts MUST fit their text and wrap above a default maximum; a shared width MUST be available through cascading styles.
- **FR-006a**: By default a callout MUST look unlike a diagram element: an accent bar on the side the lead-line attaches and a dashed lead-line.
- **FR-007**: Shape, lead-line, placement direction and gap MUST be settable by theme classes and style rules, with defaults that need no inline styling.
- **FR-008**: The format MUST provide numbered markers and a legend (001 FR-030d, FR-030g).
- **FR-009**: Validation MUST report all callout problems in one pass with stable codes and hints.
- **FR-010**: Additive within format version 0.1; existing documents MUST resolve identically.
- **FR-011**: CLI and MCP parity, resource limits, documentation, examples and shipped skills MUST be updated in the same change.

### Key Entities *(include if feature involves data)*

- **Callout**: text, optional target, placement, lead-line settings.
- **Marker**: a short label attached to a target.
- **Legend**: a list of markers with their note text.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Five callouts on a ten-element diagram can be authored with no coordinates and render with zero diagnostics and no overlaps.
- **SC-002**: Identical input produces identical geometry and image bytes.
- **SC-003**: Adding a callout changes the position of no other element or connector.
- **SC-004**: Every new property and diagnostic code has a reference entry and an executed example.

## Assumptions

- Delivery order is P1 (both stories) first, then markers and legend.
- Icons inside callouts wait for the icons feature.
- Speech-bubble shapes are optional; plain, rounded and text-only come first.
