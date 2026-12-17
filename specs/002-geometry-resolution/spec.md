# Feature Specification: Geometry Resolution

**Feature Branch**: `002-geometry-resolution`

**Created**: 2026-12-17

**Status**: Implemented (library only; CI on the pushed branch not yet confirmed)

**Input**: User description: "002 geometry-resolution: fixed-point numerics, deterministic text measurement, container layout, anchor geometry, default elbow route, line jumps, overflow, resolved-geometry fixtures. Covers FR-011 to FR-014a (resolution), FR-016, FR-016b, FR-023, FR-024, FR-024a, FR-027a to FR-027c, FR-028a, FR-028b, FR-029a (marker geometry); SC-007, SC-009, SC-011, as defined in specs/001-diagram-file-format/spec.md (feature table). Geometry halves of US4 and US5."

## Overview

Feature 001 defined the diagram file format: what an author writes. This feature defines and delivers what that file **means geometrically**. Given a valid document and its resolved theme, it computes the final position and size of every element, the exact points where connectors attach, the exact path of every connector, where crossing connectors hop, and the exact outline of every end marker. The result is a **resolved geometry** that any later feature (rendering, CLI, MCP, other element families) consumes.

The point of the feature is agreement: two independent implementations that follow the written rules must produce the same numbers, to the last digit. The format never stores computed geometry (001, FR-016a); resolution is a pure function of the document and theme.

The algorithms are already drafted in `specs/001-diagram-file-format/contracts/algorithms.md` and `anchors.md`, several with values marked provisional. This feature finalises them, makes them testable, and delivers them as code, fixtures and exhaustive documentation (Constitution Principle VIII).

Out of scope: rounded connector bends (added by feature 003 as the optional `corners` result field and the `route.radius` property), rendering to images, new element types (tables, callouts, mind maps, icons and custom SVG belong to 003 to 005), obstacle-avoiding routing, and any CLI or MCP surface (resolved geometry is a library capability here; frontends come later).

## Clarifications

### Session 2026-12-17

- Q: Which fonts form the reference metrics set? → A: One open-licensed sans-serif family (Inter) plus one open-licensed monospace family; metrics tables committed and redistributable. Fonts outside the set map to these by a documented rule.
- Q: How is the "independent second implementation" of SC-002 satisfied? → A: Hand-derived expected values for most fixtures, plus a small independent oracle in the repository for rounding, curves and markers.
- Q: Must geometry use integer arithmetic only, or may it use the platform's floating-point maths library? → A: Integer arithmetic only, with an exact integer square root and no trigonometry; curve and marker outlines are defined by integer formulas or tables.
- Q: How are indivisible thousandths distributed when `fill` children share leftover space? → A: Each child gets the share rounded down; the leftover thousandths go one each to the first children in flow order, so sizes always sum exactly to the available space.
- Q: What happens to space a `fill` child cannot use because of its min or max? → A: It is redistributed: children violating min or max are frozen at the limit, the remaining space is shared among the others, and this repeats until none violates (at most one round per `fill` child).
- Q: What does resolution return when a cycle or impossible constraint is found? → A: All or nothing: no resolved geometry, only the complete list of errors, all reported in one pass.
- Q: Is the resolved connector path shortened by its end markers? → A: No. The path runs to the attachment point; each marker outline is separate and publishes a base point where a renderer should end the visible line.
- Q: Where do requirements for this feature come from? → A: The 001 spec's feature table assigns FR-011 to FR-014a (resolution halves), FR-016, FR-016b, FR-023, FR-024, FR-024a, FR-027a to FR-027c, FR-028a, FR-028b, FR-029a (marker geometry), SC-007, SC-009 and SC-011 to this feature. Their wording in 001 is the source of truth and is not restated here except where this feature adds detail.

### Session 2026-12-17 (second pass)

- Q: When does text wrap? → A: Only when it has a definite width (a fixed width on the text or its box, or an author-set `max-width`); explicit newlines always break; otherwise the label stays on one line and grows its box.
- Q: What happens when hops on one segment would overlap? → A: They merge into one hop spanning from the first hop's start to the last hop's end.
- Q: Do curved or diagonal connectors take part in jumps? → A: No. Only orthogonal segments (elbow routes and horizontal or vertical straight lines) hop or are hopped.
- Q: Does resolved geometry include connector label boxes? → A: Yes. Each label gets an exact box from its path position (start, middle, end or fraction), offset and alignment, measured with the text model, and these boxes are obstacles for hop suppression.
- Q (user-raised): Keep the 3-segment limit on default elbow routes? → A: No. The limit is removed: the default route always leaves along the start anchor's direction and arrives through the end anchor's side, using as many segments as that needs (at most five by the rules), still with no obstacle avoidance. This amends 001's FR-027a, FR-027b and clarification.
- Q: Which side does a self-loop use by default? → A: The right side. This fixes only the side, not the attachment points: the author's anchors or fractional positions (`side@f`) are used wherever they put them, and the default points when none are given are decided in planning (not necessarily the side's midpoint).
- Q (user-raised): How are connectors spread along a side? → A: Connector entry and exit points on one side of an element MUST be evenly spaced along that side unless the author explicitly says to share a point. An author-given fractional position is explicit; sharing a point must be stated, never a side effect.
- Q: Does a side name written without a fraction mean the exact midpoint? → A: No. A bare side name (`web.right`) or a bare element id means "this side, evenly spaced with the other unpositioned ends"; only `side@f` is an explicit position. A lone connector on a side lands at its midpoint, and an author who wants the midpoint when others share the side writes `side@0.5`. This amends the 001 anchor contract, whose default and side anchors meant the side midpoint.
- Q: How does an author make two connector ends share a point? → A: By giving both the same explicit fraction (for example `right@0.5` on both); equal explicit positions mean shared, so no new syntax is needed. Unpositioned ends are spaced around explicitly positioned points on that side.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Resolve container layout to exact geometry (Priority: P1)

An agent (or a tool acting for it) has a valid document with nested containers: padding, margins, stack, flow and grid layouts, fixed, content-fit and fill-available sizes, text labels, and some explicitly positioned children. It asks for the resolved geometry and receives, for every element, an exact position and size in diagram units, with no tool discretion.

**Why this priority**: Every other geometry result (anchors, routes, jumps) depends on element boxes. Without exact, shared box geometry nothing downstream is trustworthy. This is the MVP.

**Independent Test**: Resolve a container with a title slot and three children in a horizontal stack with a gap and centre alignment; confirm each child's position and size match the documented expected numbers. Change only the stack direction to vertical and confirm child positions change while no child definition is touched.

**Acceptance Scenarios**:

1. **Given** a container with padding, a layout mode, spacing and alignment, **When** geometry is resolved, **Then** each child's position follows from those properties and the child's own margin and size rules, to the fixed precision the format defines.
2. **Given** children with fixed, content-fit and fill-available sizes plus min and max constraints, **When** resolved, **Then** leftover space is shared among fill-available children by the documented rule and min/max limits are honoured.
3. **Given** a container mixing auto-laid-out and explicitly positioned children, **When** resolved, **Then** explicit children are removed from the flow and positioned in the container's content box per their value forms (fixed, percent, relative).
4. **Given** a content-fit container with an explicitly positioned child extending past its content box, **When** resolved, **Then** the container grows to include it. **Given** a fixed-size container with the same child, **Then** the size is kept and an overflow warning is reported; with `clip` set, no warning is reported.
5. **Given** nested containers where a child's size depends on its content and the parent's on its children, **When** resolved, **Then** the result is well-defined. **Given** a genuine sizing cycle or contradictory constraints, **Then** resolution reports the cycle with the ids involved and returns no geometry at all, only the full list of errors.
6. **Given** a container type with slots (for example `card` header, body, footer), **When** content is supplied, **Then** slots are placed per the container type and theme, and empty slots occupy no space unless the theme says otherwise.

---

### User Story 2 - Measure text identically everywhere (Priority: P1)

An agent writes labels, multi-line text and wrapped paragraphs. Their sizes feed layout, so the format defines a text-measurement model with specified reference font metrics, line breaking and rounding. Fonts a theme asks for that are not in the reference set map to a reference font by a documented rule.

**Why this priority**: Content-fit sizes, centring and wrapping all depend on text size. If measurement differs between tools, no layout agrees. It is a prerequisite of Story 1 for any diagram with text.

**Independent Test**: Measure a fixed set of strings (short, long, multi-line, mixed scripts, emoji, right-to-left) at several sizes and weights and confirm width, height and line breaks equal the published expected values.

**Acceptance Scenarios**:

1. **Given** a string, a font family, size and weight from the reference set, **When** measured, **Then** width, height and line-break positions are exactly the documented values.
2. **Given** a theme requesting a font outside the reference set, **When** measured, **Then** it is mapped to a reference font by the documented rule and a diagnostic notes the substitution.
3. **Given** text outside the reference metrics' coverage (CJK, emoji, right-to-left, combining marks), **When** measured, **Then** defined fallback metrics give a deterministic result, identical across platforms.
4. **Given** text with a maximum width, **When** wrapped, **Then** line breaks follow the documented rules, including over-long words and explicit newlines.

---

### User Story 3 - Attach connectors at exact anchor points (Priority: P1)

An agent attaches connectors to built-in shapes using named anchors (edge midpoints, corners, centre, shape-specific points) and fractional edge positions such as `top@0.3`. Up to eight connectors can share one side at distinct, author-chosen points.

**Why this priority**: Precise attachment is the core connector differentiator (001, US5) and a prerequisite for routing.

**Independent Test**: Attach eight connectors to the top of one box at eight different fractional positions and confirm eight distinct, documented points. Resolve every named anchor of every built-in shape and compare to the published table.

**Acceptance Scenarios**:

1. **Given** a built-in shape and a named anchor, **When** resolved, **Then** the anchor is one exactly defined point; the per-shape anchor list is complete and documented, including the cylinder's top and bottom ellipse centres.
2. **Given** `side@f` with f in 0 to 1, **When** resolved on any built-in shape (rectangle, rounded rectangle, ellipse, diamond, cylinder), **Then** the point is the outline point reached by moving fraction f along the bounding-box side and projecting perpendicular onto the outline, per the format's rule.
3. **Given** two connectors that name the same point, **When** resolved, **Then** they share it only because the author specified it; the tool never nudges one.
4. **Given** an attachment fraction outside the valid range, **Then** it was already rejected by validation (001) and resolution never sees it.

---

### User Story 4 - Resolve default and steered elbow routes (Priority: P1)

An agent draws connectors giving only two attachments and gets one deterministic elbow route, with no limit on its number of segments, derived from the exit and entry directions, with no obstacle avoidance. When more is needed, the agent adds waypoints and segment coordinates, and the format states exactly how these combine with the default route.

**Why this priority**: Route legibility is a stated differentiator, and every tool must draw the same path.

**Independent Test**: Resolve connectors for each combination of exit/entry directions (facing, same direction, perpendicular, opposite) and compare to published expected paths; add a waypoint and a pinned segment and confirm the documented combination.

**Acceptance Scenarios**:

1. **Given** a connector with only two attachments, **When** resolved, **Then** the route is orthogonal, leaves along the start anchor's direction, arrives through the end anchor's side, and does not depend on any other element.
2. **Given** waypoints, **When** resolved, **Then** the default route applies between consecutive waypoints as documented.
3. **Given** a segment pinned by fixed, percent or relative coordinate, **When** a connected element moves, **Then** a relative or percent segment follows and a fixed one stays.
4. **Given** `straight` and `curve` routing styles, **When** resolved, **Then** the path is exactly the documented segment or curve.
5. **Given** a route that passes through an element that is not an endpoint or ancestor, **When** resolved, **Then** a warning (not an error) is reported and the route is never silently changed.
6. **Given** a self-loop or a connector between elements in different containers, **When** resolved, **Then** it follows the documented rules and fixed coordinates are interpreted in the owning container's space.

---

### User Story 5 - Show crossings with line jumps (Priority: P2)

An agent draws crossing connectors with jumps enabled. Where a horizontal segment crosses a vertical segment of a different connector, the horizontal one hops, independent of declaration order, with per-connector overrides and theme-controlled hop appearance.

**Why this priority**: Important for legibility but only meaningful once routes exist; defaults can render without it.

**Independent Test**: Resolve two crossing connectors and confirm the horizontal hops; swap declaration order and confirm identical output; apply `over`/`under`/`none` overrides and conflicting overrides and compare with documented outcomes.

**Acceptance Scenarios**:

1. **Given** two crossing connectors with default settings, **When** resolved, **Then** the horizontal segment hops over the vertical, regardless of declaration order.
2. **Given** per-connector overrides, **When** they conflict at one crossing, **Then** a documented tiebreak independent of declaration order decides.
3. **Given** T-junctions or collinear overlaps, **Then** no hop is produced; collinear overlap of two connectors raises a warning.
4. **Given** a hop that would overlap a bend, an end marker or a label, **Then** the documented suppression rule applies.
5. **Given** a theme setting hop shape and size, and a connector overriding them, **Then** the resolved hop geometry reflects the override.

---

### User Story 6 - Draw end markers with exact outlines (Priority: P2)

An agent chooses end markers from the catalogue (`arrow`, `arrow-open`, `vee`, `stealth`, `soft`, `chevron`, `double-chevron`, `dot`, `circle`, `square`, `bar`, `diamond`, `diamond-open`). Each marker has one defined outline that scales with line weight and orients along the final segment's direction.

**Why this priority**: Required for arrowheads to look identical across tools, but lower risk than layout and routing.

**Independent Test**: Resolve each marker at several line weights and in all four segment directions; compare marker outline points with the published geometry.

**Acceptance Scenarios**:

1. **Given** a marker name, line weight and end direction, **When** resolved, **Then** the marker outline is the one documented geometry, scaled and rotated exactly.
2. **Given** marker size and stroke tokens in a theme, **When** resolved, **Then** the marker scales from the line weight through those tokens.
3. **Given** a connector whose final segment is very short, **Then** the documented shortening rule keeps the marker and path consistent.

---

### User Story 7 - Check conformance with published fixtures (Priority: P1)

An implementer (or a CI job) wants proof that resolution agrees with the specification. The feature ships fixtures: documents paired with their exact expected resolved geometry, covering text, layout, anchors, routes, jumps and markers. Every geometry or style question in the fixtures has exactly one answer derivable from the specification alone.

**Why this priority**: SC-009 and SC-011 are the feature's definition of success. Without fixtures, agreement is a claim, not a fact.

**Independent Test**: Run the fixture suite against the implementation and against a second, independently written resolver built only from the written rules; both match every expected value.

**Acceptance Scenarios**:

1. **Given** each fixture, **When** the implementation resolves it, **Then** all coordinates match the expected values exactly.
2. **Given** the written rules alone, **When** a second reader derives a fixture's geometry by hand or with an independent resolver, **Then** it agrees with the expected values; any disagreement is treated as a specification bug and fixed in the specification first.
3. **Given** the same document resolved repeatedly, on different platforms and in different orders of internal processing, **Then** output is byte-identical.

---

### Edge Cases

- Zero-size, negative-size or very large elements; coordinates near the fixed-point range limit; arithmetic overflow must never occur silently.
- Content-fit containers with no children; containers whose only children are explicitly positioned.
- Fill-available children where there is no leftover space, or negative leftover space.
- Min greater than max; percent of a reference span whose size is itself content-dependent (cycle); relative references that cross containers.
- Wrapping with a maximum width narrower than the longest word; empty strings; text with only whitespace; very long single lines.
- Right-to-left, CJK, emoji and combining characters: fallback metrics must give identical results on every platform.
- A theme requests a font outside the reference set.
- Connector self-loops; ends on the same point; ends attached to opposite sides of one element; ends inside nested containers (owning-container space).
- Percent or relative segment positions pushing a route outside the diagram or through its own endpoints.
- Conflicting `over`/`under` overrides; a hop within one hop-size of a bend or end marker; jumps over jumps; collinear overlap.
- A marker on a final segment shorter than the marker length.
- Resolution of a very large diagram must stay within the same resource limits as validation (001, FR-039) and fail with a structured limit error rather than hang.
- Diagrams with warnings or errors from validation: resolution runs only on documents that passed validation and never yields partial results for invalid input.

## Requirements *(mandatory)*

### Functional Requirements

Requirement IDs `FR-011` to `FR-029a` are defined in `specs/001-diagram-file-format/spec.md` and this feature delivers their resolution halves. The requirements below add the detail this feature is responsible for; they use a new `G-` prefix to avoid renumbering 001.

**Numerics and coordinates (FR-011d)**

- **G-001**: All geometry MUST use the format's fixed-precision numbers (thousandths of a diagram unit) and integer arithmetic only. Resolution MUST NOT use binary floating point, and MUST NOT call a platform maths library (including sine, cosine and square root), for any value that affects output.
- **G-002**: Every arithmetic step that can lose precision (division, percent, proportional scaling, square roots for ellipse and rounded-corner points) MUST have a documented rounding rule and a documented rounding point; square roots MUST be exact integer square roots with a stated rounding rule; curve and marker geometry MUST be defined by integer formulas or tables, with no trigonometry. Results MUST be identical across platforms.
- **G-003**: Arithmetic that would exceed the representable range MUST produce a structured error naming the element and property, never wrap, saturate silently or panic.
- **G-004**: Positions MUST be interpreted in the parent container's content box (elements) or the owning container's space (connector coordinates and waypoints), Y-down, origin top-left, as FR-011d states.

**Text measurement (FR-016b)**

- **G-010**: The format MUST publish a reference metrics set: for each reference font, per-character advance widths, ascent and descent, for the sizes and weights themes can request, in fixed-precision units.
- **G-011**: Line height, wrapping, line breaking (including explicit newlines and over-long words), alignment, and the rounding of the final text box size MUST be fully specified.
- **G-011a**: Text MUST wrap only when it has a definite width: a fixed width on the text or its box, or an author-set `max-width`. Explicit newlines always break. Otherwise the label stays on one line and a content-fit box grows to fit it.
- **G-012**: A requested font outside the reference set MUST map to a reference font by a documented rule, and resolution MUST report which mapping was used.
- **G-013**: Characters outside the reference coverage (CJK, emoji, right-to-left, combining marks, control characters) MUST have documented fallback metrics.
- **G-014**: Measurement MUST be a pure function of text, resolved font properties and maximum width.

**Container layout (FR-011 to FR-014a, FR-016)**

- **G-020**: Resolution order MUST be defined: style cascade, then text measurement, then bottom-up size resolution, then top-down position resolution, then connector resolution.
- **G-021**: Stack (horizontal and vertical), flow/wrap, grid, and none/explicit layouts MUST each have a complete algorithm covering main and cross axes, gap, alignment, margins and padding.
- **G-022**: Fixed, content-fit and fill-available sizes with min and max MUST resolve deterministically. Leftover space MUST be shared equally among `fill` children, each share rounded down, with the remaining thousandths assigned one each to the first `fill` children in flow order so the sizes sum exactly to the available space; when a `fill` child violates its min or max it MUST be frozen at that limit and the remaining space re-shared among the other `fill` children, repeating until none violates (at most one round per `fill` child), with the same remainder rule applied each round.
- **G-023**: Explicitly positioned children MUST be excluded from flow and positioned by their value forms; content-fit containers MUST include them in their size (FR-014a); fixed-size containers MUST keep size and raise an overflow warning unless `clip` is set.
- **G-024**: Container slots MUST be placed per container type and theme; empty slots occupy no space unless the theme says otherwise.
- **G-025**: Sizing or reference cycles and contradictory constraints MUST be detected and reported with the ids involved; if any such error is found, resolution MUST return no resolved geometry at all, only the complete list of errors, all reported in one pass.
- **G-026**: Auto-layout MUST never produce overlapping siblings or non-finite coordinates (INV-M5); explicit positions MAY overlap.
- **G-027**: The canvas rectangle MUST be computed deterministically: a fixed `canvas.size` gives `(0, 0, w, h)`; `auto` gives the bounds of all elements, connector paths, label boxes and marker outlines plus the `space.canvas` margin (default 16 diagram units when the token is absent).

**Anchors and attachments (FR-023, FR-024, FR-024a, SC-007)**

- **G-030**: Every built-in shape (rectangle, rounded rectangle, ellipse, diamond, cylinder) and every built-in container type MUST publish its full anchor list with exact definitions, including the cylinder's top and bottom ellipse centres.
- **G-031**: `side@f` MUST resolve per FR-024a for every shape, including rounded and curved outlines, with documented behaviour at f = 0 and f = 1 and in corner regions.
- **G-032**: Up to 8 connectors on one side MUST be attachable at distinct author-specified points; the tool MUST NOT move an author-specified attachment point to avoid sharing.
- **G-033**: Connector ends that attach to the same side of an element without an explicit position MUST be placed at evenly spaced points along that side. Two connector ends share a point only when the author explicitly says they share it. The order in which connector ends take the spaced points MUST be deterministic and independent of declaration order, and the spacing rule (including how it treats ends with explicit positions on the same side) MUST be specified exactly.
- **G-033a**: A side name without a fraction, and a bare element id (whose side is chosen by the default-anchor rule), MUST mean "this side, spaced evenly with the other unpositioned ends"; only `side@f` is an explicit position. A single unpositioned end on a side MUST land at the side's midpoint. This amends the 001 anchor contract (`contracts/anchors.md`), which MUST be updated in the same change.
- **G-033b**: Sharing a point MUST be expressed only by giving the connector ends the same explicit fraction on the same side; unpositioned ends on that side MUST be spaced evenly among the remaining free positions, avoiding every explicitly positioned point, by a rule that is specified exactly and does not depend on declaration order.

**Routes (FR-027a to FR-027c)**

- **G-040**: The default elbow route MUST be fully specified for every combination of exit and entry direction, with no limit on the number of segments, always leaving along the start anchor's direction and arriving through the end anchor's side, independent of any other element.
- **G-041**: Waypoints, segment coordinates and segment alignment MUST combine with the default route by documented rules; the default route applies between consecutive waypoints.
- **G-042**: `straight` and `curve` routing styles MUST be fully specified, including curve control geometry.
- **G-043**: A route passing through a non-endpoint, non-ancestor element MAY be reported as a warning; the route MUST NOT be rerouted.
- **G-044**: Self-loops, connectors between elements in different containers, and connectors whose ends coincide MUST each have defined routes.
- **G-044a**: A self-loop whose attachments do not name a side MUST leave from the element's right side by default. The default side does not fix the attachment points: when the author names anchors or fractional positions, those exact points apply, with the exit and entry directions of their sides, and the route is U-shaped with the stub length from the algorithm contract. When the author names no points, the loop's two ends are evenly spaced along that side together with any other unpositioned connector ends there (G-033); they are not placed at the side's midpoint.
- **G-045**: Each connector text label MUST resolve to an exact box (position and size) from its path position (start, middle, end, or fraction along the path), offset and alignment, measured with the text model (G-014); label boxes MUST appear in the resolved geometry and act as obstacles for hop suppression (G-052).

**Jumps (FR-028a, FR-028b)**

- **G-050**: Hop selection MUST depend only on geometry and documented tiebreaks, never on declaration order.
- **G-051**: `none`, `over` and `under` overrides, conflict resolution, theme-controlled hop shape (`arc`, `gap`, `square`) and size, and per-connector overrides MUST be fully specified.
- **G-050a**: Only orthogonal segments (elbow routes, and straight lines that are exactly horizontal or vertical) MUST take part in jumps; `curve` connectors and diagonal straight lines never hop and are never hopped.
- **G-051a**: Hops on one segment that overlap or touch MUST merge into a single hop spanning from the first hop's start to the last hop's end; the merged hop's shape follows the documented rule.
- **G-052**: T-junctions and collinear overlaps MUST NOT hop; collinear overlap of two connectors MUST be reported as a warning; hops too close to bends, end markers or labels MUST follow a documented suppression rule.

**Markers (FR-029a)**

- **G-060**: Every catalogue marker (`arrow`, `arrow-open`, `vee`, `stealth`, `soft`, `chevron`, `double-chevron`, `dot`, `circle`, `square`, `bar`, `diamond`, `diamond-open`) MUST have one exact outline defined in marker units, scaled by line weight through theme tokens, and oriented along the final segment's direction with defined rounding.
- **G-061**: The resolved path MUST run to the attachment point and MUST NOT be shortened by markers. Each marker outline MUST publish a base point where a renderer ends the visible line, and the behaviour when the final segment is shorter than the marker MUST be defined.

**Output, determinism and limits**

- **G-070**: On success resolution MUST yield a **resolved geometry** structure: per element box, per connector anchor points, path, hops, label boxes and marker outlines, plus all warnings with locations; it MUST be deterministic and byte-identical across runs and platforms (INV-D1, INV-D3).
- **G-071**: Resolution MUST be pure: no clock, randomness, environment, network or file access (INV-D2).
- **G-072**: Resolution MUST enforce resource limits (element count, nesting depth, work budget) and fail with structured `limit.*` errors, never hang or exhaust memory (Constitution VI).
- **G-073**: Every diagnostic raised by resolution MUST have a stable code, location, message and hint, and be listed in the generated reference (INV-C2, INV-Q5).
- **G-074**: Resolution MUST accept only documents that passed validation, and never fail for validity reasons a validator could have caught (INV-M2).

**Fixtures and documentation (SC-009, SC-011, Constitution VIII)**

- **G-080**: A conformance fixture set MUST pair documents with exact expected resolved geometry, covering every algorithm, every built-in shape and container type, every marker, and every edge case above.
- **G-081**: Every algorithm this feature delivers (text measurement, container layout, anchors and spacing, default route, jumps, labels, markers, rounding points) MUST be finalised in this feature's contracts: every `[provisional]` value in them MUST be decided and recorded, and no value left provisional at release. The mind map (A5) and callout auto-placement (A6) algorithms stay in 001's contracts and are finalised by features 005 and 004.
- **G-082**: Documentation MUST describe every algorithm, rounding point, anchor, marker, token and diagnostic with a worked, executed example (INV-Q4, INV-Q5), and the website MUST build.
- **G-083**: Specification defects found while building fixtures MUST be fixed in the specification artifacts before the code (project workflow).
- **G-084**: This feature adds two properties to the format: `max-width` (a positive length, on `text` and box-like elements; the author-set width of G-011a) and the style property `route.stub` (a positive length used by default routes, default 16 units). Each MUST be added test-first to the model, generated schemas, reference documentation and examples in the same change.

### Key Entities

- **Resolved geometry**: the complete, deterministic result of resolving a document: element boxes, connector paths, hops, marker outlines, warnings.
- **Fixed-precision number**: a value in thousandths of a diagram unit, the only numeric type allowed to affect geometry.
- **Reference metrics set**: the published font metrics (and fallback rules) used for text measurement.
- **Text box**: width, height, line breaks and line positions computed for a string under a font and maximum width.
- **Box**: position and size of an element in its parent's content box.
- **Anchor**: a named or fractional point on an object's outline or interior.
- **Route**: the ordered points (or curve) of a connector between two attachments, in its owning container's space.
- **Label box**: the exact position and size of a connector's text label.
- **Hop**: a local detour in a segment at a crossing, with shape and size.
- **Marker outline**: the exact shape of a connector end marker after scaling and orientation.
- **Conformance fixture**: a document plus its exact expected resolved geometry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

The identifiers below are this feature's own. 001's SC-007, SC-009 and SC-011 are delivered through SC-003, SC-002 and SC-001 respectively; elsewhere in this feature's artifacts `SC-n` always means this list.

- **SC-001**: Every fixture in the conformance set resolves to exactly the expected geometry: 100% of coordinates, sizes and text boxes match, with zero tolerance. (Delivers 001's SC-011.)
- **SC-002**: An independently written second resolver, built only from the written rules, matches the primary resolver on 100% of fixtures; each disagreement found is traced to a specification fix. (Delivers 001's SC-009 and SC-011.)
- **SC-003**: Eight connectors can attach to one side of a box at eight distinct author-specified points, and none shares a point unless the author chose so. (Delivers 001's SC-007.)
- **SC-004**: Resolving the same document 1,000 times, on at least three operating systems and in randomised internal processing order, yields byte-identical results every time.
- **SC-005**: A 5,000-element document resolves in under 5 seconds in a release build on the reference machine (4 physical cores).
- **SC-006**: For randomly generated valid documents, resolution never panics, never yields non-finite or overflowing values, never overlaps auto-laid-out siblings, and never exceeds its resource limits without a structured error.
- **SC-007**: Reordering elements or connectors in a document (without changing meaning) changes no resolved coordinate.
- **SC-008**: 100% of diagnostics raised by resolution have a reference entry with an executed example, and 100% of algorithms and rounding points have a documented, executed worked example.
- **SC-009**: No `[provisional]` marker remains in this feature's contracts at release.

## Assumptions

- Resolution is a library capability in the core crate; CLI and MCP exposure comes with later features and is not part of this one.
- Documents reaching resolution have passed 001 validation; resolution adds its own checks only for conditions that need geometry (cycles, overflow, unsolvable constraints).
- The reference font set is small and fixed for this format version; adding fonts later is a minor, versioned change. Themes asking for other fonts rely on the documented mapping rule.
- Text measurement is by published metrics tables, never by querying the operating system's fonts.
- The five built-in shapes and four built-in container types from 001 are the only objects needing anchors in this feature; tables, entities, callouts, mind maps and custom SVG add theirs in features 003 to 005.
- The line-height default and other values marked `[provisional]` in `contracts/algorithms.md` are decided during planning and clarification of this feature, not assumed final.
- Curved routes (`curve`) are in scope because 001 already lets documents request them; their geometry is specified with the same fixed-precision rules.
- Governing constraints: constitution Principles I, III, V, VI, VII, VIII and invariants INV-D1 to D3, INV-M2, INV-M5, INV-C1 to C3, INV-S1, INV-S2, INV-S5, INV-Q4, INV-Q5.
- The reference metrics set is one open-licensed (SIL OFL) sans-serif family, Inter, plus one open-licensed monospace family, for example JetBrains Mono. Their metrics tables are derived from the fonts, committed to the repository and redistributable; the exact monospace family and the tables' provenance and licences are recorded during planning.
- Agreement (SC-002) is shown by expected values derived by hand from the written rules for most fixtures, plus a small independent oracle, written only from the rules and kept in the repository as a test, for the numerically tricky parts: rounding points, curve geometry and marker outlines.
