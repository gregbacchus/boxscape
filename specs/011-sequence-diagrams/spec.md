# Feature Specification: Sequence Diagrams

**Feature Branch**: `011-sequence-diagrams`

**Created**: 2026-12-30

**Status**: Draft

**Input**: "Add support for sequence diagrams." Coverage: "As much as possible. Please feel free to also research the important parts of a rich sequence diagram."

Delivered after `010-icons-and-svg`. The feature set below follows UML 2.5 interactions and what Mermaid and PlantUML users rely on.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Participants and messages (Priority: P1)

An agent lists participants and then messages in order, with no coordinates; lifelines, spacing and arrows follow.

**Acceptance Scenarios**:

1. **Given** participants and messages, **When** rendered, **Then** messages read top to bottom in file order and no label overlaps.
2. **Given** synchronous, asynchronous, reply and self messages, **Then** each looks distinct.
3. **Given** a long label, **Then** participants spread or the label wraps.

### User Story 2 - Activation and lifetime (Priority: P1)

Activation bars (nested too), and participants created or destroyed part way down.

### User Story 3 - Fragments (Priority: P1)

`alt`/`else`, `opt`, `loop`, `par`, `critical`, `break`, a plain `group`, and `ref` to another interaction, nested.

### User Story 4 - Reading aids (Priority: P2)

Notes (over, left, right), callouts, automatic numbering, section dividers, delays ("5 minutes later"), and boxes grouping participants.

### User Story 5 - Rich participants (Priority: P2)

Actor, service, database, queue and boundary looks, plus any icon from feature 010, so agents, models and tools are recognizable. Streamed responses and messages to or from outside the diagram (found, lost).

## Requirements *(mandatory)*

- **FR-001**: Messages MUST be an ordered list; order is time. No coordinates are required.
- **FR-002**: Layout MUST be automatic and deterministic.
- **FR-003**: Stories 1 to 5 MUST be expressible.
- **FR-004**: Participants MUST have consistent sizes, and long text MUST wrap, adjustable by cascading styles.
- **FR-005**: Styling MUST come from themes and classes; defaults need none.
- **FR-006**: Validation MUST report all problems at once (unknown participant, reply without a call, unbalanced activation, create after use).
- **FR-007**: Additive within format version 0.1, with CLI and MCP parity, documentation, examples and a new shipped skill.

## Out of scope

Timing diagrams, time-axis scaling, and interaction overview diagrams.
