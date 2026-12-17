# Feature Specification: Diagram File Format

**Feature Branch**: `001-diagram-file-format`

**Created**: 2026-12-17

**Status**: Draft (scope: format core; see Feature Scope and Roadmap)

**Input**: User description: "Define the boxscape diagram file format: git- and diff-friendly, layout- and style-focused (not auto-layout-focused), themed styling, boxes/containers/icons/text/connectors, container layout and slots, tables and ERDs, mind maps, built-in and custom (SVG) objects, rich snap points and fractional edge positions, elbow connectors with controllable segments and line jumps. Scope: the format specification and its JSON Schema, not the renderer, CLI, or MCP server."

## Overview

A boxscape diagram is a text document that fully describes what a diagram looks like: what exists, where it sits, how it is styled, and how connectors run between things. Unlike Mermaid, PlantUML or D2, which let a tool decide layout so that humans can author by hand, this format makes **layout and style first-class and explicit**, because its primary authors are AI agents (with humans reviewing diffs). It must be pleasant to diff in git, compact through theming, and rich enough for architecture diagrams, ERDs and mind maps.

"Users" of this feature are: **authoring agents** (generate and edit diagrams), **tools** (validate, render, convert; consumers of the format), and **human reviewers** (read diffs and files in git).

## Feature Scope and Roadmap

The format is large, so it is delivered as a sequence of features that share this specification as their requirements source. **This feature (001) delivers the format core**: syntax, canonical form, versioning, the data model for the core element types, value-form grammar, validation, the generated JSON Schema, themes and the cascade, and exhaustive documentation with examples for everything it ships. Requirements tagged `[→ 00N]` below are **specified here but delivered by a later feature**; this feature defines their data shape only where noted, and tags the rest as deferred. Each later feature starts with its own `/speckit-specify` seeded from the tagged requirements, extends the format by a **minor version** (FR-006), and must keep every earlier feature's fixtures passing.

| Feature | Delivers | User stories | Requirements |
|---|---|---|---|
| **001 diagram-file-format** (this) | Syntax, canonical form, versioning, model for `box`, `container`, `text`, `connector` (data and validity only), value-form grammar and static checks, themes and cascade, validation, schema, docs | US1, US2, US3, US9 (and the data/validity half of US4, US5) | FR-001 to FR-015a, FR-016a, FR-017 to FR-022, FR-026 to FR-030 (properties and validation only), FR-037 to FR-041 |
| **002 geometry-resolution** | Fixed-point numerics, text measurement, container layout, anchor geometry, default elbow route, jumps, overflow, resolved-geometry fixtures | geometry halves of US4, US5 | FR-011 to FR-014a (resolution), FR-016, FR-016b, FR-023, FR-024, FR-024a, FR-027a to FR-027c, FR-028a, FR-028b, FR-029a (marker geometry); SC-007, SC-009, SC-011 |
| **003 tables-and-erd** | Table and entity elements, row anchors, cardinality notations, ERD fixtures | US6 | FR-020c, FR-031 to FR-033a |
| **004 callouts-and-annotations** | Callouts, notes, markers, legend, lead-lines, auto-placement | US10 | FR-030a to FR-030j |
| **005 mind-maps-icons-svg** | Mind maps, icon libraries, custom SVG objects and anchors | US7, US8 | FR-025 to FR-025b, FR-034 to FR-036 |

Documentation (Constitution Principle VIII) is delivered by **every** feature for what it ships.

## Clarifications

### Session 2026-12-17

- Q: What kind of text syntax should a boxscape diagram file use? → A: YAML, restricted to a strict subset with a canonical writer (fixed key order, one property per line), not a custom grammar or JSON.
- Q: When a container lays out children automatically and text size affects the result, should the file store only layout rules or also computed positions? → A: Rules only; computed geometry is never stored, and the format defines a deterministic text-measurement model so all conforming tools compute identical geometry.
- Q: When a connector only names its two ends, should the format define how the elbow route is computed, and how smart should it be? → A: Yes. The format specifies a simple deterministic elbow route (exit direction to entry direction; the 3-segment limit was later removed by feature 002, so the route uses as many segments as honouring both directions needs; no obstacle avoidance). Authors steer routes with segment positions, alignment, and waypoints; tools may warn when a route crosses an element but do not reroute.
- Q: How much of CSS should the theme language borrow for selectors and expressions? → A: Constrained CSS-like: selectors by type, class, slot name, and direct-child/descendant context; named tokens; fixed documented specificity; no expressions, attribute/pseudo selectors, or `!important`.
- Q: In what space and units are positions measured? → A: Elements are positioned in their parent container's content box; connector fixed coordinates are in the connector's owning-container space (nearest common ancestor of its two ends). Units are abstract diagram units (1 unit = 1 px at 100% scale), Y axis down, origin top-left, fixed-precision decimals.
- Q (user-raised): Should the format support callouts and comments with lead-lines? → A: Yes: callouts and notes with lead-lines to elements, anchors, rows, connector points, or free points; numbered markers; callouts excluded from auto-layout flow. Details such as legends are left for planning.
- Q: Can a lead-line attach to a whole container or its slots? → A: Yes. Containers use box anchors, and each slot is a named sub-target with its own box anchors; applies to connectors and markers as well.
- Q: Should the format ever move a callout automatically to avoid overlaps? → A: Per-callout opt-in (`place: auto`) with a fully specified deterministic algorithm; callouts without it are never moved, and a validator warns on overlaps for explicitly placed callouts. (User chose this over explicit-only.)
- Q: Should the format generate a legend for numbered markers? → A: Yes, an optional `legend` element listing marker numbers with their note text in marker order; legends for styles, colours, or icons are out of scope.
- Q: Should diagrams carry descriptive text for non-visual readers? → A: Yes, optional: diagram title, description, and a source URL, plus an optional description on any element, used for accessible output; a warning (not an error) if the diagram has no title. Header metadata is embedded in output images where the format allows.
- Q: How does a custom SVG object say where connectors attach, and how does it scale? → A: Box anchors by default, plus ellipse anchors (compass names and angles), plus anchors declared in the document in viewBox coordinates; aspect ratio preserved by default.
- Q: What can a table cell hold, and how are widths and heights decided? → A: Text plus an optional icon or badge; column widths fixed, content-fit, or fill-remaining; row height is the tallest cell; no merged cells or arbitrary nested elements.
- Q: Which relationship notations should ERDs support? → A: Crow's-foot and UML multiplicity labels (selectable per connector and by theme), plus a catalogue of non-UML arrowheads. Chen is out of scope.
- Q (user-raised): Should containers support an icon? → A: Yes, an optional `icon` slot on every container type, from namespaced built-in libraries (Lucide plus at least one product/technology icon set) or custom SVG.
- Q: Which container types should the format provide, and how are slots defined? → A: A small built-in set with fixed slots per type: `group` (title, body), `card` (header, body, footer), `panel` (title, subtitle, body), `lane` (header, body). Themes style and adjust slot layout but cannot add or remove slots.
- Q: How should mind maps place their branches? → A: The author gives the topic hierarchy and a side per first-level branch; the format defines a deterministic two-sided tree layout driven by theme spacing, and any topic can override its position.
- Q: How should a theme build on other themes? → A: Ordered extends list (later overrides earlier), tokens merge by name, cycles are errors. Additionally (user): built-in base themes ship with the format, and styling is layered theme → diagram-level stylesheet → container-scoped stylesheet → element inline, more local winning.
- Q: What should happen when an explicitly positioned child extends outside its container's bounds? → A: Content-fit containers grow to include it; fixed-size containers keep their size and report a warning; `clip` is an opt-in per container.
- Q: When two connectors cross and jumps are on, which hops? → A: Geometry rule: the horizontal segment hops over the vertical one, independent of declaration order, with per-connector `none` / `over` / `under` overrides. (Declaration order was the user's initial expectation; geometry rule adopted as trial and may be revisited.)
- Q (user-raised): Can positions, including elbow segments, use fixed, percent, and relative values? → A: Yes. Three value forms (fixed, percent of a reference span, relative to one reference plus offset) apply to all positions and sizes, with no arithmetic expressions.
- Q: Which built-in shapes should the first version include? → A: Core set: rectangle, rounded rectangle, ellipse, diamond, cylinder, plus the text, icon, table, entity, container, and topic element types. Other shapes are expressed as custom SVG and may become built-ins later without breaking the format.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Author a basic diagram with explicit layout (Priority: P1)

An authoring agent writes a diagram containing boxes, text and connectors placed with explicit positions and sizes, plus a theme reference. A tool can parse and validate it, and the result is unambiguous: the same file always means the same diagram.

**Why this priority**: Without a core model of elements, geometry, and connectors there is no format. Every other story builds on this.

**Independent Test**: Write a diagram of three boxes and two connectors with labels; validate it; confirm the validator accepts it and reports exactly the intended structure. Introduce one deliberate error (a connector referencing a missing box) and confirm it is reported with its location.

**Acceptance Scenarios**:

1. **Given** a file with boxes, text, and connectors, **When** it is validated, **Then** it is accepted and every element's position, size, and style are fully determined by the file plus its theme.
2. **Given** a connector that references a nonexistent element, **When** validated, **Then** the problem is reported with the element's identity and location, along with any other problems found in the same pass.
3. **Given** the same diagram expressed twice with elements declared in different orders, **When** normalised, **Then** both produce byte-identical files.

---

### User Story 2 - Review and merge diagram changes in git (Priority: P1)

A human reviewer opens a pull request in which an agent moved one box and restyled another. The diff shows only those two small changes, readable as text, and two agents editing different parts of the same diagram merge without conflicts.

**Why this priority**: Git-friendliness is the headline constraint; it shapes the whole format.

**Independent Test**: Take a 50-element diagram, move one element, change one theme class on another, and compare the files: the diff touches only the lines for those two elements. Edit two distant elements on two branches and merge: no conflict.

**Acceptance Scenarios**:

1. **Given** a canonical diagram, **When** one element's position changes, **Then** exactly the lines describing that position change and no unrelated lines move.
2. **Given** an element is added, **When** the file is re-saved in canonical form, **Then** the addition appears as contiguous added lines, with no reflow of existing ones.
3. **Given** two branches that edit different elements, **When** merged by git's standard text merge, **Then** they merge cleanly and the result is still a valid diagram.

---

### User Story 3 - Style through themes instead of inline styling (Priority: P1)

An agent assigns elements to classes/roles (for example "service", "database", "warning") and a theme defines how each looks. Switching the theme restyles the whole diagram without touching any element.

**Why this priority**: Keeps files small and diffs meaningful, and makes consistent look-and-feel achievable by agents.

**Independent Test**: Apply two different themes to the same diagram file and confirm that no element data differs, only the theme reference; confirm an element-level override beats the theme.

**Acceptance Scenarios**:

1. **Given** elements referencing style classes, **When** the theme changes, **Then** all appearance changes come from the theme and no element needs editing.
2. **Given** a theme defining tokens (colours, fonts, spacing scale), **When** a rule references a token, **Then** changing the token value changes every use.
3. **Given** a style rule matching an element by type, class, or container context, **When** several rules match, **Then** a documented precedence decides the outcome deterministically, and an inline override has the highest precedence.
4. **Given** a diagram that references an unknown class or token, **When** validated, **Then** it is reported with a suggestion for the closest known name.

---

### User Story 4 - Lay out contents inside containers (Priority: P2)

*Scope: 001 delivers the data model and validity rules; layout resolution and the geometry acceptance scenarios are delivered by 002.*

An agent builds a container (for example a "VPC" or "Service" group) with padding and margins, children arranged by auto-layout (stack, flow, or grid, with alignment and spacing) or by explicit position, and slots such as title, subtitle, header and footer whose placement is governed by the container type and theme.

**Why this priority**: Real diagrams are nested groups; a drawing-program layout vocabulary is what makes the format layout-focused.

**Independent Test**: Define a container with a title slot and three children in a horizontal stack with gap and centre alignment; confirm the geometry is fully computable from the file and theme, and that changing the stack direction changes child placement without altering the children's own definitions.

**Acceptance Scenarios**:

1. **Given** a container with padding, a layout mode, spacing and alignment, **When** its geometry is resolved, **Then** each child's final position follows from those properties and the child's own margin and size rules.
2. **Given** a container mixing auto-laid-out children and explicitly positioned children, **When** resolved, **Then** the two kinds are handled by documented rules (explicit children are removed from flow and positioned relative to the container).
3. **Given** a container type with title, subtitle, header and footer slots, **When** content is supplied for a slot, **Then** it is placed per the container type and theme; empty slots occupy no space unless the theme says otherwise.
4. **Given** nested containers, **When** a child's size depends on its content and the parent's size depends on its children, **Then** resolution is well-defined and reports cycles that cannot be resolved.

---

### User Story 5 - Connect objects precisely with elbow connectors (Priority: P2)

*Scope: 001 delivers connector data, attachment grammar and validity; anchor geometry, default route and jumps are delivered by 002.*

An agent draws connectors between objects, choosing exactly where each attaches (a named anchor such as `top`, a corner, or a fractional position like "30% along the top edge"), so several connectors on one side fan out instead of converging. Routes are orthogonal by default, with controllable segment positions so lines can line up or steer clear of each other, and line jumps where crossings are unavoidable.

**Why this priority**: Connector legibility is the main complaint about existing tools and a core differentiator.

**Independent Test**: Attach four connectors to the top of one box at four distinct fractional positions and confirm they have four distinct attachment points. Declare two crossing connectors with jumps enabled and confirm the crossing is marked on the designated connector.

**Acceptance Scenarios**:

1. **Given** a built-in object, **When** a connector names an anchor on it, **Then** the anchor resolves to one well-defined point on that object's outline or inside it.
2. **Given** a connector using an edge position such as "top at 0.3", **When** resolved, **Then** the point lies 30% of the way along that edge; values outside the valid range are rejected.
3. **Given** a connector with an elbow route, **When** the agent pins a segment's coordinate or aligns it with another connector's segment, **Then** the route honours that constraint while staying orthogonal.
4. **Given** two connectors that cross, **When** line jumps are enabled, **Then** the format states which connector hops and in what style; the choice is deterministic.
5. **Given** an elbow connector whose middle segment is positioned by percent or relative to an element edge, **When** one of the connected elements is moved, **Then** the segment follows (scaling with the span or tracking its reference), while a segment with a fixed coordinate stays where it is.
6. **Given** a connector whose end style is specified (arrowhead, open/filled, diamond, crow's-foot, none), **When** resolved, **Then** each end can have an independent style, plus optional text labels at defined positions along the connector.

---

### User Story 6 - Draw ERDs and tables (Priority: P2)

*Scope: delivered by 003.*

An agent describes entities with columns (name, type, key markers such as primary/foreign/unique, nullability) and relationships with cardinality notation on each end. The result is an ERD where relationship lines attach to specific rows, not just the entity box.

**Why this priority**: ERDs were an explicit requirement and need row-level attachment, which stresses the anchor model.

**Independent Test**: Define two entities and a one-to-many relationship attached from a primary-key row to a foreign-key row; validate; confirm both ends resolve to the named rows and carry the cardinality markers.

**Acceptance Scenarios**:

1. **Given** a table with a header and rows/columns, **When** content is supplied, **Then** each row and cell is individually addressable (for styling and connector attachment).
2. **Given** an entity with typed columns and key markers, **When** validated, **Then** duplicate column names or keys that reference unknown columns are reported.
3. **Given** a relationship with cardinality on both ends (zero-or-one, exactly-one, zero-or-many, one-or-many), **When** resolved, **Then** the correct end markers are determined from the notation selected by the theme or the connector.

---

### User Story 7 - Draw mind maps (Priority: P3)

*Scope: delivered by 005.*

An agent describes a mind map as a central topic with nested branches. Branch placement may be explicit or derived from simple rules (side, level spacing), and branch lines follow themed styles.

**Why this priority**: Requested, but follows the container/connector foundations and is lower risk to defer.

**Independent Test**: Define a central topic with two levels of branches on both sides; validate; confirm every branch's parent relation, side, and level are determined.

**Acceptance Scenarios**:

1. **Given** a hierarchy of topics, **When** validated, **Then** the parent-child structure is unambiguous and cycles are rejected.
2. **Given** branches assigned to a side of the central topic, **When** resolved, **Then** placement follows the format's two-sided tree layout with theme spacing, and an explicit position on a topic overrides it (its descendants follow).

---

### User Story 8 - Use icons and custom objects (Priority: P3)

*Scope: delivered by 005.*

An agent places a predefined icon by name, or supplies a custom SVG as an object, and connects to it. A custom object declares its own anchors (named points and edge ranges) so connectors can attach just like on built-in ones.

**Why this priority**: Extends the vocabulary; needs the anchor model from Story 5 to be stable first.

**Independent Test**: Place a built-in icon and a custom SVG object; attach connectors to a built-in anchor and to a custom-declared anchor; confirm both resolve. Reference a nonexistent icon name and confirm a helpful error.

**Acceptance Scenarios**:

1. **Given** a predefined icon name, **When** validated, **Then** it resolves to a known icon; unknown names are rejected with close-match suggestions.
2. **Given** a custom SVG object, **When** validated, **Then** its bounds are determined and unsafe content (scripts, external references) is rejected.
3. **Given** a custom object with declared anchors, **When** a connector targets one, **Then** it resolves as for built-ins; connectors targeting an undeclared anchor are rejected.

---

### User Story 9 - Tools validate and evolve the format safely (Priority: P2)

A tool (or CI job) validates any file against a published, machine-readable schema, receives all errors at once with locations and fix hints, and can tell which format version a file uses. Older files keep working or are migrated by documented rules.

**Why this priority**: Constitution Principles V and I demand versioned, schema-backed contracts and agent-friendly errors.

**Independent Test**: Validate a file with three distinct mistakes; get three errors with locations and hints. Validate a file declaring a future major version; get a clear "unsupported version" error.

**Acceptance Scenarios**:

1. **Given** any file, **When** validated against the published schema plus semantic rules, **Then** every problem is reported in one pass with a stable error code, location, and a hint.
2. **Given** a file declaring an unsupported major version, **When** validated, **Then** it is rejected with a version error rather than partially interpreted.
3. **Given** a file that is valid but not in canonical form, **When** normalised, **Then** the result is canonical and semantically identical.

---

### User Story 10 - Annotate complex diagrams with callouts and notes (Priority: P2)

*Scope: delivered by 004.*

An agent labels a busy diagram by adding callouts: text notes placed in free space, each tied to the thing it explains by a lead-line (leader). A callout can point at a whole element, a specific anchor, a table row, a spot on a connector, or an arbitrary point. A plain note without a lead-line is also possible, and numbered markers can tag spots on the diagram so longer explanations can sit elsewhere.

**Why this priority**: Labelling complex diagrams cleanly is a stated need, and callouts keep labels out of crowded areas without losing the link to what they describe.

**Independent Test**: Add a callout to a box and another to a connector's midpoint, each with a lead-line; move the target and confirm the lead-line follows while the callout stays put; delete the target and confirm the dangling reference is reported.

**Acceptance Scenarios**:

1. **Given** a callout with a lead-line to an element anchor, **When** the element moves, **Then** the lead-line's attached end follows it and the callout keeps its own position (which may itself be fixed, percent, or relative).
2. **Given** a callout targeting a point on a connector (by fractional position along its path), **When** the connector's route changes, **Then** the lead-line end stays on the connector at that fraction.
3. **Given** a note with no lead-line, **When** placed using the usual value forms, **Then** it behaves as a text box with callout styling from the theme.
4. **Given** numbered markers placed on several targets and callouts or notes carrying the matching numbers, **When** validated, **Then** duplicate or unmatched numbers are reported.
5. **Given** a callout whose target does not exist, **When** validated, **Then** the error names the callout and the missing target.

---

### Edge Cases

- Empty diagram (no elements) is valid; a diagram with duplicate element identifiers is not.
- Connectors from an element to itself (self-loops); connectors between elements in different containers; connectors that attach to an element inside a collapsed or hidden container.
- Zero-size or negative-size elements; absurd coordinates; non-finite numbers.
- Children extending outside their container: content-fit containers grow to include them; fixed-size containers keep their size and the overflow is a warning, unless the container opts in to clipping.
- Auto-layout cycles (a container sized by children that are sized by the container).
- Text that is very long, multi-line, contains markup-like characters, or right-to-left scripts.
- A container-scoped rule that conflicts with a diagram-level rule of higher specificity (the more local layer wins); a scoped stylesheet that targets elements outside its subtree (no effect, warning).
- Themes that omit a rule for an element type; theme references that are circular; theme inheritance conflicts.
- Percent or relative segment positions that push a route outside the diagram, or across the connected elements themselves; references that form cycles (A aligned to B, B aligned to A).
- An auto-placed callout with no free position within the maximum search distance (fallback plus warning); two auto-placed callouts competing for the same free space (resolved by canonical order); auto-placement relative to a target that is itself relative to the callout.
- A callout whose lead-line target is hidden, clipped, or inside a collapsed container; a lead-line that crosses text or other callouts; two callouts overlapping each other; callouts positioned relative to targets that are themselves relative to the callout (reference cycles).
- Two connectors with conflicting `over`/`under` overrides at the same crossing; a hop that would overlap a bend, an end style, or a label.
- Two connectors requesting the same anchor or overlapping segments; jumps over jumps.
- Custom SVG with scripts, external resources, or no usable bounds.
- Text in scripts or fonts outside the reference metrics set (CJK, emoji, right-to-left): defined fallback metrics must still give identical results across tools.
- Very large diagrams (thousands of elements): format and canonicalisation must remain practical.
- Unknown properties/elements in a newer minor version (forward compatibility).
- A `source` URL with a non-http(s) scheme, embedded credentials, or unescaped characters; descriptions containing markup-like text (must be escaped, never interpreted) in embedded image metadata.
- Mixed line endings, byte-order marks, tabs, and non-canonical whitespace.
- YAML features outside the permitted subset (anchors, aliases, tags, merge keys, implicit booleans/numbers, duplicate keys, flow style).

## Requirements *(mandatory)*

### Functional Requirements

**Document and diff-friendliness**

- **FR-001**: The format MUST be a plain-text document with a defined canonical form, such that normalising any valid document yields exactly one byte sequence.
- **FR-001a**: The document syntax MUST be a restricted subset of YAML: block style only; UTF-8 with LF line endings; fixed indentation width; no anchors, aliases, merge keys, custom tags, or multi-document streams; no reliance on implicit type coercion (ambiguous scalars such as `no`, `on`, `1e3`, or `0777` are always written quoted or typed explicitly by the schema). Any document outside the subset MUST be rejected with a located error.
- **FR-001b**: Comments MAY appear in documents; the canonical writer MUST preserve comments attached to their element or property, and MUST NOT let them affect meaning.
- **FR-002**: Canonical form MUST be line-oriented: each element and each of its properties appears so that a change to one property alters only the lines for that property.
- **FR-003**: Canonical ordering of elements and properties MUST be defined and stable, independent of authoring order, and MUST NOT depend on hash or locale ordering. Lists whose order is part of the meaning (theme `extends` order, stylesheet rule order used as the cascade tie-break per FR-019, waypoints) keep their authored order and are documented as order-significant; all other lists and maps have a defined canonical order.
- **FR-004**: Element identifiers MUST be stable and author-assigned (or deterministically derived from content), so that unrelated edits never rename them.
- **FR-005**: Adding, removing, or moving one element MUST NOT cause unrelated elements to change in the canonical text (no global renumbering, reindexing, or reflow).
- **FR-006**: The format MUST carry an explicit format version and MUST define compatibility rules for unknown fields and unsupported versions.

**Core model**

- **FR-007**: A diagram MUST consist of a header (version, theme reference, canvas settings) and a set of elements, with connectors, in a nesting hierarchy.
- **FR-007a**: The diagram header MUST support optional descriptive metadata: `title`, `description`, and `source` (an absolute http or https URL identifying where the diagram's source document lives). Validation MUST warn when a diagram has no title and MUST reject a `source` that is not a well-formed absolute http(s) URL.
- **FR-007b**: The format MUST define the set of header metadata (title, description, source URL, format version) that renderers are expected to embed in output images where the output format allows it (for example as SVG title/description and metadata, and as metadata fields in raster and document outputs), and the names those fields take, so that an image can be traced back to its source and described without being viewed. Embedding is performed by renderers (out of scope here); this feature defines the fields and their meaning.
- **FR-008**: The element vocabulary MUST include at minimum: box, container, text, icon, custom (SVG) object, connector, callout and note, marker, table, entity (for ERDs), and mind-map topic.
- **FR-008a**: The built-in box shapes for this version MUST be exactly: rectangle, rounded rectangle, ellipse, diamond, and cylinder. Adding a shape in a later version MUST NOT change the meaning of existing documents.
- **FR-009**: Every element MUST have a unique identifier, a type, and optional class names, a human-readable name, and free-form metadata that does not affect rendering.
- **FR-009a**: Any element MAY carry an optional `description` intended for non-visual readers (AI agents, screen readers). Descriptions are used for accessible text in rendered output, are never required, and never affect geometry or style.
- **FR-010**: Text MUST be attachable to elements (as labels and slot content) and to connectors (as labels at defined positions); text supports multi-line content and defined alignment and wrapping behaviours.

**Geometry and layout**

- **FR-011** `[→ 002]`: Elements MUST support explicit position and size, with a defined coordinate system, units, and origin, and with positions relative to the parent container by default. (Position/size properties and value-form grammar: 001; resolution: 002.)
- **FR-011d**: Coordinates MUST be expressed in abstract diagram units (1 unit = 1 px at 100% scale) in a Y-down space with the origin at the top-left of the space. An element's position is in its parent container's content box; a connector's fixed coordinates and waypoints are in its owning container's space, defined as the nearest common ancestor of its two attached elements (the diagram root if none). Numbers MUST use a defined fixed precision (decimal places) so results are identical across tools and platforms.
- **FR-011a**: Wherever a position or size is given (element position and size, margins and gaps, connector segment coordinates, waypoints, label offsets), the format MUST accept these value forms (end-relative applies to connectors only), all resolving deterministically:
  - **Fixed**: an absolute number in the documented unit and coordinate space. It never moves when other things move, which is the form to use when things must line up.
  - **Percent**: a percentage of a documented reference span (for an element, the parent's content box along that axis; for a connector segment, the span between the connector's two attachment points along the segment's perpendicular axis). It scales when the reference changes.
  - **Relative**: one named reference (an element edge or anchor, or a connector end) plus an optional signed offset, for example "the right edge of element A, plus 16". It follows the reference when it moves, and is the form for alignment ("same coordinate as B's top edge").
  - **End-relative** (connectors): a signed distance measured from the connector's start or end attachment point, along the segment's axis (for example "20 out from the start" or "20 before the end"). It keeps a constant-length stub at an end however far apart the ends are, and follows that end when it moves. Distances are measured in the direction of travel away from the named end.
- **FR-011b**: The value forms MUST be limited to one reference plus one offset; the format MUST NOT include arithmetic expressions (consistent with FR-018a). Offsets MAY reference theme tokens (for example a spacing token).
- **FR-011c**: Validation MUST report relative references that cannot be resolved (missing target, reference cycles, or contradictory constraints on the same value) with the involved ids.
- **FR-012** `[→ 002]`: Containers MUST support padding, per-child margin, alignment (both axes), gap/spacing, and a layout mode of at least: none/explicit, stack (horizontal/vertical), flow/wrap, and grid. (Layout properties as data and validation: 001; layout resolution: 002.)
- **FR-013** `[→ 002]`: Size rules MUST support fixed, content-fit (hug), and fill-available (stretch) behaviours, with optional min/max constraints. (Size-rule properties as data and validation: 001; resolution: 002.)
- **FR-014** `[→ 002]`: A container MAY mix auto-laid-out and explicitly positioned children; the format MUST define precisely how each is treated and how conflicts are resolved. (Properties and validation: 001; resolution: 002.)
- **FR-014a** `[→ 002]`: A container whose size is content-fit MUST include all of its children, including explicitly positioned ones that extend past its content box, in its computed size. A container with a fixed size MUST keep that size; any child extending outside its bounds MUST be reported as a warning (not an error). A container MAY opt in to clipping (`clip`), in which case overflow is hidden and no warning is raised. (Overflow warning and `clip` property: 001 data; geometry: 002.)
- **FR-015**: Containers MUST expose named slots whose set is fixed by the container type (FR-015a); slot content MUST be declared by slot name in the document, and each slot lays out its content according to the slot's layout, which has a default defined by the container type and which the theme MAY adjust (placement, size, alignment, padding, gap, direction) but MUST NOT add to or remove from the slot set.
- **FR-015a** (the `icon` slot is delivered by 005): The built-in container types for this version are exactly: `group` (slots: title, body), `card` (header, body, footer), `panel` (title, subtitle, body), and `lane` (swimlane; header, body, with the header on the side by default). Every container type, in addition to its listed slots, MUST also offer an optional `icon` slot holding a single icon (FR-035) placed per the type and theme (for example beside the title or header). Each type's slot names, default slot layout, and default child layout MUST be specified. Declaring content for a slot the type does not have MUST be a validation error. Additional container types MAY be added in later versions without changing the meaning of existing documents.
- **FR-016** `[→ 002]`: Given a document and its theme, resolution of every element's final geometry MUST be fully determined by the format's rules (no tool discretion), and unresolvable situations (cycles, impossible constraints) MUST be reported.
- **FR-016a**: The file MUST NOT store computed (resolved) geometry for auto-laid-out content; it stores only authored rules and explicit sizes/positions.
- **FR-016b** `[→ 002]`: The format MUST define a deterministic text-measurement model (a specified set of reference font metrics, wrapping, line-breaking, and rounding rules) so that every conforming tool computes identical text sizes, and therefore identical layout, for the same document and theme. Fonts a theme requests that are not in the reference set MUST map to a reference font by a documented rule.

**Styling and themes**

- **FR-017**: Elements MUST be styleable by reference to classes and types, not by repeating full style on each element.
- **FR-018**: Themes MUST define named tokens (for example colour, typography, spacing, stroke) and rules that select elements by type, class, and structural context and assign style properties and slot layouts, in a CSS-like manner.
- **FR-018a**: The theme language MUST be a constrained CSS-like language: selectors match by element type, class, slot name, and structural context (direct-child and descendant); values may reference named tokens. It MUST NOT include expressions (`calc()`-style arithmetic), attribute or pseudo-class selectors, or an `!important` mechanism.
- **FR-019**: The format MUST define a deterministic cascade. Between layers (FR-020b), the more local layer always wins regardless of selector specificity; between nested container-scoped stylesheets, the nearer ancestor wins. Within one layer, higher selector specificity wins, and for equal specificity the later rule (in extends order, then document order) wins. Inline per-element overrides have the highest precedence. Inheritance of properties from parent to child MUST be defined per property (for example text colour inherits; borders do not).
- **FR-020**: Themes MUST be usable as separate files and as built-in themes shipped with the format, and a theme MAY extend an ordered list of other themes: later entries override earlier ones, the theme's own tokens and rules override everything it extends, tokens merge by name, and rules follow the cascade in FR-019. A cycle in the extends list MUST be a validation error.
- **FR-020a**: The format MUST ship a small set of versioned built-in base themes (at least a default light theme, a dark theme, and a minimal monochrome theme) that every document can reference by name and then customise. Built-in themes are immutable per version: a change to one is a new versioned name, so existing documents never change appearance silently.
- **FR-020b**: Styling MUST be layerable at four levels, from least to most specific: (1) extended and built-in themes, (2) a diagram-level stylesheet embedded in the document, (3) container-scoped stylesheets that apply only to that container's descendants, and (4) per-element inline overrides. Each level uses the same constrained rule language (FR-018a).
- **FR-020c** (connector selectors: 001; entity and table selectors: 003): Entity-, table-, and connector-specific styling (for example ERD key markers or connector line styles) MUST be targetable by the same selectors, so a stylesheet at any level can style them without per-element repetition.
- **FR-021**: Referencing an unknown theme, class, or token MUST be a validation error with close-match suggestions.

**Connectors**

- **FR-022**: A connector MUST reference a start and an end, each being an element plus an attachment spec; connectors MAY also attach to table rows/cells and to other documented sub-parts.
- **FR-023** `[→ 002]`: Every built-in object type MUST publish a set of named anchors (not limited to four side midpoints), including at least edge midpoints, corners, centre, and, where meaningful for the type, type-specific points. (Anchor names validated in 001; geometry: 002.)
- **FR-024** `[→ 002]`: Attachments MUST support fractional positions along an edge or range (for example top at 0.3), with defined valid ranges and defined behaviour on rounded or irregular outlines. (Fraction syntax and range validated in 001; geometry: 002.)
- **FR-024a** `[→ 002]`: For every built-in shape, a fractional edge position `side@f` MUST be defined as the point on the shape's outline reached by moving along the shape's bounding-box side by fraction f (0 to 1, from the start of the side in a documented direction) and then projecting perpendicular to that side onto the outline, taking the outline point nearest the side. Each shape's documented anchors (midpoints, corners or extremal points, centre) MUST be listed per shape, and the cylinder MUST additionally expose its top and bottom ellipse centres.
- **FR-025** `[→ 005]`: Custom objects MUST be able to declare additional named anchors and anchor ranges, expressed in the object's own coordinate space (for SVG, its `viewBox`) so that they scale with the object, in the same terms as built-ins.
- **FR-025a** `[→ 005]`: Every custom object MUST also receive two default anchor families without declaring them: (1) **box anchors** (edge midpoints, corners, centre, and fractional edge positions on its bounding box, as for a rectangle), and (2) **ellipse anchors** (points on the ellipse inscribed in its bounding box, by compass name N/NE/E/SE/S/SW/W/NW and by angle in degrees, 0 at east and increasing clockwise in the Y-down space). The built-in ellipse shape MUST expose the same ellipse anchor family.
- **FR-025b** `[→ 005]`: A custom SVG object MUST scale to its box preserving aspect ratio by default (fit inside and centre), with an option to stretch, so that declared anchors land at identical positions in every conforming tool.
- **FR-026**: Connectors MUST support routing styles including at least elbow (orthogonal; the default), straight, and curved.
- **FR-027**: Elbow connectors MUST allow controlling the route: the exit/entry direction, the coordinate of individual segments, alignment of a segment with another connector's segment or an element edge, and explicit waypoints.
- **FR-027a** `[→ 002]`: When a connector gives only its two attachments, the format MUST define one deterministic default elbow route, derived from the exit and entry directions of the attachments and with no limit on its number of segments: it MUST leave along the start attachment's direction and arrive through the end attachment's side. The default route MUST NOT depend on other elements (no obstacle avoidance), so that all conforming tools produce the same path. (`route` properties validated in 001; default route algorithm: 002.)
- **FR-027b** `[→ 002]`: Routes avoiding obstacles, or taking a path other than the default, MUST be expressed with explicit waypoints and/or segment coordinates; the format MUST define how waypoints combine with the default route (for example, the default applies between consecutive waypoints).
- **FR-027c** `[→ 002]`: A tool MAY diagnose (as a warning, not an error) a connector whose resolved route passes through an element that is not one of its endpoints or ancestors; it MUST NOT silently reroute.
- **FR-027d**: Elbow segment coordinates and waypoints MUST accept all four value forms of FR-011a, so an author can pin a segment at a fixed coordinate, place it at a percentage of the span between the ends, set it a fixed distance from either end, or align it relative to another element's edge or another connector's segment; the segment follows its reference when an end element moves, and the route stays valid.
- **FR-028**: The format MUST support line jumps (hops) at connector crossings, controllable globally, per connector, and by theme.
- **FR-028a** `[→ 002]`: By default, where a horizontal segment crosses a vertical segment of a different connector, the horizontal segment hops over the vertical one. This rule depends only on geometry, never on declaration order. A connector MAY set its jumps to `none` (it neither hops nor is hopped, as far as its own segments are concerned) or to `over` / `under` to override the default at its crossings; where two overrides conflict, the outcome is defined by a documented tiebreak that does not depend on declaration order.
- **FR-028b** `[→ 002]`: Hop appearance (shape such as arc, gap, or square; size) MUST come from the theme and be overridable per connector. Segments that merely touch (T-junctions) or overlap collinearly MUST NOT hop; collinear overlap of two connectors MUST be reported as a warning.
- **FR-029**: Each connector end MUST independently support an end style (including arrowheads of several shapes, open/filled, diamond, circle, and ERD cardinality markers, or none), and the connector MUST support line style (solid/dashed/dotted), weight, and colour via classes.
- **FR-029a** (marker names and catalogue: 001; marker geometry: 002): The format MUST provide a catalogue of visually consistent, non-UML end markers (each with one defined geometry that scales with line weight) in addition to the cardinality markers, including at least: `arrow` (filled), `arrow-open`, `vee`, `stealth` (concave), `soft` (rounded tip), `chevron`, `double-chevron`, `dot`, `circle`, `square`, `bar`, `diamond`, and `diamond-open`. Marker size and stroke scale from the line weight via theme tokens, and markers MUST orient correctly on the final segment's direction.
- **FR-030**: Connectors MUST support text labels at defined positions (start, middle, end, or fractional along the path) with an offset and alignment.

**Callouts and annotations**

- **FR-030a** `[→ 004]`: The format MUST provide a `callout` element: a text block (with optional icon) positioned using the value forms of FR-011a, with an optional lead-line to a target. A `note` is a callout without a lead-line. Both are styled by class and theme like any element.
- **FR-030b** `[→ 004]`: A lead-line's target MUST be expressible as: an element (default anchor), a named or fractional anchor on an element (FR-023, FR-024), a table row or cell, a fractional position along a connector's path, or a free point given with the usual value forms. A lead-line end MUST follow its target when the target moves or the connector reroutes.
- **FR-030c** `[→ 004]`: Lead-lines MUST support straight and elbow routes using the same route and segment-control rules as connectors (FR-026, FR-027a to FR-027d), an independent end style at the target (for example dot, arrow, or none, from FR-029a) and at the callout, and attachment to any anchor of the callout box. By default lead-lines neither hop nor are hopped at crossings (jumps `none`), and this is overridable.
- **FR-030d** `[→ 004]`: The format MUST support numbered markers: small themed badges (a number or short label) attached to a target in the same ways as lead-line targets (FR-030b), with matching numbers carried by callouts or notes so longer explanations can sit elsewhere. Validation MUST report duplicate markers and markers with no matching text, or text with no matching marker, as warnings.
- **FR-030e** `[→ 004]`: Callouts MAY be placed inside containers (positioned in the container's content box, taking part in or excluded from the container's auto-layout per FR-014) or at the diagram root; a callout's lead-line MAY cross container boundaries. A callout MUST be excludable from container auto-layout flow so that annotating a diagram does not move the things being annotated.
- **FR-030f** `[→ 004]`: Callout shapes (for example plain box, rounded box, speech-bubble style, or text without a box) are chosen by theme class from a defined set, and a callout's text follows the same measurement and wrapping rules as other text (FR-016b).

- **FR-030g** `[→ 004]`: The format MUST provide an optional `legend` element, placed like any other element, that lists numbered markers (FR-030d) with the text of their matching notes, ordered by marker and laid out as a simple stack (marker badge beside its text) styled by theme. A note referenced by a legend is drawn only in the legend, not separately, and the marker text is authored once, on the note. A legend MAY be restricted to a subset of markers by group. Legends for line styles, colours, or icons are out of scope for this version.

- **FR-030h** `[→ 004]`: A callout MUST be placeable explicitly (value forms of FR-011a) or by opting in to auto-placement (`place: auto`). Callouts without the opt-in are never moved by any tool; a conforming validator MUST warn when an explicitly placed callout overlaps an element, text, or another callout.
- **FR-030i** `[→ 004]`: Auto-placement MUST be fully specified by the format as a deterministic algorithm so that all conforming tools place the callout identically. At minimum it MUST define: the preferred direction(s) from the target (author-settable, with a default); a minimum gap (theme token); a fixed candidate search order and step size; the obstacles considered (elements, text, and callouts already placed) and their bounds; the maximum search distance; and the fallback when no free position is found (the first candidate, plus a warning). Auto-placed callouts MUST be processed in canonical element order, not authoring order, and MUST NOT move any other element. The computed position is never stored in the file (FR-016a).

- **FR-030j** `[→ 004]`: Connectors, lead-lines, and markers MUST be able to target a container as a whole (using the container's box anchors and fractional edge positions) and each of its slots by name (for example `title`, `header`, `footer`), where a slot target resolves to the slot's own box with its own box anchors. An empty slot MUST NOT be targetable (validation error) unless the theme reserves space for it.

**Tables and ERDs**

- **FR-031** `[→ 003]`: Tables MUST support a header, rows, and columns, in which rows and cells are individually addressable for styling and for connector attachment.
- **FR-031a** `[→ 003]`: A table cell MUST hold text and MAY additionally hold one icon or one badge (a short styled text token); cells MUST NOT hold arbitrary elements or span multiple rows or columns in this version. Column widths MUST each be fixed, content-fit, or fill-remaining; a row's height MUST be the height of its tallest cell, so every row and cell has a computable position (using FR-016b). Row-level connector attachment MUST use the row's vertical midpoint by default, with fractional positions available along the row's side.
- **FR-032** `[→ 003]`: Entities MUST support named, typed columns with key markers (primary, foreign, unique) and nullability, and validation of references between them.
- **FR-033** `[→ 003]`: Relationships MUST support cardinality on each end, at least zero-or-one, exactly-one, zero-or-many, and one-or-many.
- **FR-033a** `[→ 003]`: Cardinality MUST be renderable in two notations, selectable per connector and by theme: crow's-foot end markers, and UML-style multiplicity text labels (`0..1`, `1`, `0..*`, `1..*`) at the connector ends. The same document MUST be switchable between notations without changing its cardinality data. Chen notation is out of scope for this version.

**Mind maps**

- **FR-034** `[→ 005]`: Mind maps MUST be representable as a hierarchy of topics rooted at a central topic, with a side (left or right) for each first-level branch, and themed branch styling.
- **FR-034a** `[→ 005]`: The format MUST define a deterministic two-sided tree layout for mind maps: topics are placed by depth and sibling order on their side of the central topic, with level spacing and sibling spacing taken from the theme, and each subtree sized from its content (using FR-016b). Any topic MAY override its computed position using the value forms of FR-011a; a topic's descendants then follow it unless they are overridden too.
- **FR-034b** `[→ 005]`: Mind map branches MUST be connectors (or an equivalent defined branch element) that can be styled by depth and side via the theme, and are subject to the same attachment and route rules as other connectors where those apply.

**Icons and custom objects**

- **FR-035** `[→ 005]`: The format MUST reference icons by namespaced, versioned name (`library:name`) from built-in icon libraries, and MUST support embedding or referencing custom SVG as an object or as an icon. Any box, container (via its `icon` slot), or table/entity header MAY carry an icon.
- **FR-035a** `[→ 005]`: The built-in icon libraries for this version MUST include a general-purpose UI icon library (Lucide) and at least one library of common product/technology icons (for example cloud-provider or developer-tool icons). Single-colour icons take their colour from the theme; multi-colour product icons keep their native colours unless the theme requests a mono treatment. The exact additional libraries, and confirmation that their licences permit bundling and redistribution, are decided in planning.
- **FR-036** `[→ 005]`: Custom SVG MUST be validated: scripts, event handlers, and external resource references are rejected, and a usable bounding box is required.

**Validation and schema**

- **FR-037**: A machine-readable JSON Schema MUST describe the document's structure, and additional semantic rules (references, uniqueness, constraints) MUST be specified as testable validation rules.
- **FR-038**: Validation MUST report all problems in one pass, each with a stable error code, a location (element id and property path or line), a message, and where possible a fix hint.
- **FR-039**: Validation MUST enforce resource limits (document size, nesting depth, element count) with a distinct error for exceeding them.
- **FR-040**: The format MUST be round-trip stable: parsing then writing canonical form then parsing yields an identical model.
- **FR-041**: The specification MUST define a worked example set (at least: architecture diagram, ERD, mind map, themed variant) that serves as conformance fixtures. Each feature contributes the examples for what it ships: 001 delivers the architecture and themed examples; the ERD example arrives with 003, and the mind map and icon/custom-SVG examples with 005.

### Key Entities

- **Diagram**: The root document. Has a format version, theme reference, canvas settings, and a hierarchy of elements and connectors.
- **Element**: Anything with an identity, type, class names, geometry rules, and optional text. Specialised as Box, Container, Text, Icon, Custom Object, Table, Entity, Topic.
- **Container**: An element holding children with a layout mode, padding, spacing, alignment and named slots.
- **Slot**: A named region of a container, from the fixed set for its container type (for example title, subtitle, header, footer, body), with a defined default layout that the theme may adjust.
- **Callout / Note / Marker**: A text annotation with an optional lead-line to a target (element, anchor, row, point on a connector, or free point), and numbered badges that tag targets and link to annotation text.
- **Connector**: A link between two attachments with a route style, route controls, end styles, labels, and jump behaviour.
- **Attachment / Anchor**: A reference to a point or range on an element (named anchor, edge fraction, table row/cell).
- **Theme**: A set of tokens and selector-based rules (plus slot layouts, container-type defaults, notation choices) that style a diagram; may extend an ordered list of other themes. Built-in themes ship with the format.
- **Stylesheet**: A set of rules in the theme rule language embedded at diagram level or scoped to a container's subtree.
- **Style Class**: A named label an element carries so theme rules can target it.
- **Table / Entity / Relationship**: Structured content for ERDs: columns, keys, cardinality.
- **Topic**: A mind map node with parent, side, and level.
- **Icon / Custom Object**: A predefined or user-supplied visual with declared bounds and anchors.
- **Validation Diagnostic**: A coded, located, hinted problem report.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Moving one element or changing one element's class in a 100-element diagram changes no more than 3 lines of the canonical text.
- **SC-002**: Two branches that edit different elements of the same diagram merge without conflict in at least 95% of 1,000 randomised edit-pair trials.
- **SC-003**: Normalising any valid document twice yields byte-identical output, and parse → canonical write → parse yields an identical model for 100% of the conformance fixtures.
- **SC-004**: Restyling a whole diagram by switching its theme requires editing exactly one reference in the diagram file (zero element edits).
- **SC-005**: An authoring agent, given only the schema and format guide, produces a valid architecture diagram (about 20 elements, nested containers, 15 connectors) on the first attempt in at least 80% of trials, and on the second attempt (using validation feedback) in at least 95%.
- **SC-006**: Every deliberately introduced error in the fixture suite is reported in a single validation pass with a code, location, and hint; no error masks another.
- **SC-007** `[→ 002]`: Up to 8 connectors can attach to one side of a box at distinct, author-specified points with no two sharing an attachment point unless the author specifies so.
- **SC-008** `[grows across features]`: The conformance set covers an architecture diagram, an ERD with row-level relationship attachment, a mind map, and an icon/custom-SVG diagram, each with at least one themed variant.
- **SC-009** `[geometry questions → 002; style questions: 001]`: Every geometry or style question in the conformance fixtures has exactly one answer derivable from the specification alone (verified by two independent readers or implementations agreeing).
- **SC-010**: Validation of a 5,000-element document completes in under 2 seconds in a release build on the reference machine (4 physical cores, x86-64 or ARM64 from 2020 or later, 16 GB RAM).
- **SC-011** `[→ 002]`: For every fixture, two independent conforming implementations compute resolved geometry that matches exactly (same integer or fixed-precision coordinates) for all elements, including text-dependent sizes.

## Assumptions

- The format is **text-based** and is authored mainly by AI agents; humans mostly read and review it. Hand-authoring ergonomics are secondary but should not be hostile.
- The syntax family is decided: a restricted YAML subset (FR-001a). The exact property names and document layout are still design decisions resolved in clarification and planning, subject to FR-001..FR-006 (canonical, line-oriented, diff-friendly).
- Rendering, CLI, and MCP are out of scope. The format's resolution semantics (FR-016) are specified in this document and its contracts so independent implementations agree; they are delivered as code and fixtures by feature 002 (see Feature Scope and Roadmap).
- Obstacle-avoiding auto-routing is out of scope for the format; the default route is deliberately simple and fully specified (FR-027a). Tools may offer optional routing assistance that proposes explicit waypoints, but the file always records them.
- A single diagram is a single document (one canvas/page); multi-page diagrams and cross-file references (other than themes and shared icon/SVG assets) are out of scope for this version.
- Interactivity, animation, and live data bindings are out of scope.
- Other diagram families (sequence, flowchart-specific shapes beyond generic boxes, UML-specific notation, charts) are out of scope for v1 but must remain addable without breaking the format (FR-006).
- Predefined icon set contents and licensing are decided separately; the format only requires named, versioned references.
- The format is pre-1.0; breaking changes are allowed but versioned per the constitution (Principle V).
- Governing constraints: constitution Principles I, III, V, VI and invariants INV-D1, INV-M1..M5, INV-C1..C3, INV-I4, INV-S1..S3.
