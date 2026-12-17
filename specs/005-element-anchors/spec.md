# Feature Specification: Element Anchors and Default Sizing

**Feature Branch**: `005-element-anchors`

**Created**: 2026-12-18

**Status**: Draft

**Input**: User description: "Add an `anchor` property to elements saying which point of the element sits at its `at` position, written as a pair like `at` and `size`, defaulting to center/center. Boxes default to size [160, fit] (compact [120, fit]) and default color blue; the default box width (and likely height) is a theme token. Containers default to center/center and size [fit, fit]." This was part of the original request for the modern themes and was missed. It amends 001 (meaning of `at`), 002 (layout contract L6, L10), 003 (unstyled box fill) and 004 (pinned theme versions).

## Overview

Today an element's `at` is always its **top-left corner**, and a box with no `size` is exactly as big as its text. That makes diagrams awkward to author: an agent that thinks "put the database in the middle of the canvas" must first compute the box size and subtract half of it, and unstyled boxes come out as ragged, differently-wide pills.

This feature adds two things to the format, plus the two changes described after them:

1. **An element anchor**: a per-element setting for which point of the element (a corner, an edge midpoint, or the center) is placed exactly at `at`. Anchoring is about *placement of one element*, not about connector attachment points.
2. **Sensible default sizes and color**: an unstyled box is a uniform, readable card (blue, fixed width, height fitted to its text), and a container fits its content. The default box size is a theme value, so a theme such as `compact` changes it.

Terminology: this document calls the new property the **element anchor** (property name `anchor`). The existing *connector anchors* (named points on a shape where connectors attach, 002 `anchors-and-spacing.md`) are unrelated and keep their meaning.

This is a **breaking change** pre-1.0 (Constitution, Governance): the meaning of `at` changes for every element that has one and no `anchor`. A migration note records what moves and how to keep old placement.

A third change comes from the owner's instruction in this session: **all spelling becomes en-US** (`center`, `color`, `gray`, `behavior`, ...) across the format and the project, and the rule is added to `AGENTS.md`.

A fourth change, asked for in the clarification: **containers that fit their content wrap its tight bounds** (panning), so content can be placed anywhere, including at negative coordinates, and an author can add or remove elements without editing the others.

Out of scope: any change to connector attachment, new element types, new layout modes and new child alignment properties.

## Clarifications

### Session 2026-12-18

- Q: What shape and vocabulary does `anchor` take, and which spelling? → A: A pair `[h, v]` with each value `start`, `center` or `end` (the same vocabulary as `align`, axis-neutral: `start` is left or top, `end` is right or bottom). The spelling is **en-US everywhere**, so the middle value is `center`.
- Q: Spelling policy? → A: The owner asked for en-US spelling across the whole project (format keywords, token names, style properties, class names, diagnostics, docs, comments), and for that rule to be added to the project instructions. `centre` becomes `center`, `colour` becomes `color`, `grey` becomes `gray`, and so on. This is a pre-1.0 breaking rename and is part of this feature.
- Q: Property name? → A: `anchor`. Documentation says **element anchor** for the new property and **connector anchor** for the existing named attachment points.
- Q: Scope for elements without `at` and for children of stack, flow and grid containers? → A: The owner chose "no `at` means the anchor is placed at (0, 0)" and added that containers need **child alignment properties** for auto-layout, like Figma. How these two fit together is open (below).
- Q: New theme versions or edit in place? → A: Edit in place. The product is in development and nobody asked for old pins to stay (004 FR-004's "keep old pins available" is withdrawn); the owner will say when that policy changes. The owner wrote "update the themes (@1)"; whether that means collapsing today's `@1` and `@2` into a single `@1` is open (below).

### Session 2026-12-18 (second pass)

- Q: What does an element with no `at` do? → A: Literally what the owner chose: its anchor point is placed at the container's local origin (0, 0). Because containers now wrap their content (next answer), a centered element with no `at` is not cut off: the container grows around it.
- Q: Panning containers → A: The owner wants to "put stuff anywhere" and have the container wrap the bounds of its content, like a Miro frame, so elements can keep being added on the left or top with minimal edits to the rest. Decision: a container that is `fit` on an axis wraps the tight bounds of its content on that axis, negative coordinates included, and its local origin may lie outside its box. This is the default and has no switch in this version (YAGNI; the impact analysis is in the Overview of `research.md`). Fixed-size axes do not pan. The root canvas already works this way.
- Q: Child alignment properties for auto-layout? → A: The existing `align` (cross axis) and `justify` (main axis) of `layout` are already the Figma-style alignment; no new property is added. Only their spelling changes (`center`). They are documented as the child alignment properties.
- Q: Built-in theme versions? → A: Collapse to `@1` only: `default@1`, `compact@1`, `vivid@1`, `night@1`, all carrying the new look. The `@2` files, the old `@1` content and references to `@2` are removed; the retirement hints keep pointing to the surviving names.

### Session 2026-12-18 (third pass, resolved from the contracts without new owner input)

- Q: Which relative references stay valid on a panning axis? → A: A relative `at` or size whose target is **inside the same container** (a sibling or a sibling's descendant) stays valid, because the container's origin cancels out of the difference. A target that is the container itself, one of its ancestors, or any element outside it is `layout.cycle`, with a hint. This keeps the common "place next to a sibling" pattern working.
- Q: Does the format version header (`boxscape: "0.1"`) change? → A: No; the product is in development and the breaking changes are recorded in the migration note (research R13).
- Q: What does a `fit`-valued size token do when referenced from an element's `size`? → A: It is `fit` (research R14).

## User Scenarios & Testing *(mandatory)*

### User Story 0 - One spelling: en-US (Priority: P1)

An author or agent never has to remember which spelling a keyword uses: every format keyword, token namespace, style property, class, anchor name, diagnostic text and document page uses en-US (`center`, `color`, `gray`). The project instructions state the rule so future work follows it.

**Why this priority**: The new `anchor` values are written once, in the final spelling. Doing the rename first avoids a second breaking change and is a precondition for the other stories.

**Independent Test**: A repository-wide check finds no British variants in the format surface (keywords, schema, built-in themes, examples, diagnostics) or in prose; every shipped example and snapshot still resolves.

**Acceptance Scenarios**:

1. **Given** the generated schema, built-in themes, examples and diagnostics, **When** searched for the old spellings (`centre`, `colour`, `grey` and the other words listed in the migration note), **Then** none are found.
2. **Given** a document using an old spelling (`align: centre`, `$colour.fill.blue`, `text.colour`, `.grey`), **When** validated, **Then** the diagnostic names the new spelling in its hint, so an agent can fix it in one step.
3. **Given** `AGENTS.md`, **When** read, **Then** it states the en-US rule.
4. **Given** the migration note, **When** read, **Then** it lists every renamed keyword, token namespace, class and anchor name.

---

### User Story 1 - Place an element by its center (Priority: P1)

An author writes `at: [400, 300]` for a box and no `anchor`. The box is centered on that point. To pin the box by another point, the author adds `anchor` (for example its top-left corner, or its bottom edge midpoint) and the element is placed so that exact point sits at `at`.

**Why this priority**: This is the headline capability the owner asked for, and it changes the meaning of every positioned element.

**Independent Test**: Resolve one box of known size with `at: [100, 100]` under each of the nine anchor values and check the resolved box origin against a table.

**Acceptance Scenarios**:

1. **Given** a box 160 wide and 40 tall with `at: [100, 100]` and no `anchor`, **When** resolved, **Then** its box is x 20 to 180, y 80 to 120 (center at 100, 100).
2. **Given** the same box with the anchor at its top-left, **When** resolved, **Then** its box starts at (100, 100), which is what `at` meant before this feature.
3. **Given** each of the nine anchor values, **When** resolved, **Then** the anchor point of the resolved box equals `at` exactly, in every case.
4. **Given** a box whose size is odd (for example 161 wide), **When** centered, **Then** the offset follows one documented rounding rule and the result is identical on every run and platform.
5. **Given** an `at` written relative to another element (the `web.right` value form plus an offset), **When** the element has an anchor, **Then** the relative value still yields the position of the anchor point.

---

### User Story 2 - Uniform default boxes (Priority: P1)

An author writes a box with only text. It is blue (the default palette color), 160 wide and as tall as its text needs. Under the `compact` theme the same box is 120 wide. The author can still write any `size` explicitly, including `fit`, to override either axis.

**Why this priority**: Without this, center anchoring would be fragile (box sizes vary with text) and the default look is not the one the owner described.

**Independent Test**: Resolve a diagram of three boxes with different text lengths and no styling; check equal widths, fitted heights, and the blue fill, then repeat under `compact`.

**Acceptance Scenarios**:

1. **Given** a box with no `size` and no styling, **When** resolved with the default theme, **Then** width is 160 and height fits the text, and the fill is the blue pastel and the text the matching blue ink (contrast at least 4.5:1).
2. **Given** the `compact` override, **When** the same box is resolved, **Then** its width is 120.
3. **Given** `size: [fit, fit]` on a box, **When** resolved, **Then** the theme default is ignored and both axes fit the text.
4. **Given** `size: [200, auto]` on a box, **When** resolved, **Then** width is 200 and the height is fitted, not taken from the theme.
5. **Given** a long label in a default box, **When** resolved, **Then** the text wraps inside the 160 width and the height grows to fit; the text is never clipped.
6. **Given** a theme that sets a different default box width or height token, **When** resolved, **Then** the box uses that value, with no change to the diagram.

---

### User Story 3 - Containers fit their content and center by default (Priority: P2)

A container with no `size` fits its content in both directions, as today, and when placed with `at` is centered on that point unless an anchor says otherwise.

**Why this priority**: Consistency with boxes; the size half is already today's behavior and only needs to be stated and kept.

**Independent Test**: Resolve a container holding two boxes with `at`, with and without `anchor`, and check its box and its children's absolute positions.

**Acceptance Scenarios**:

1. **Given** a container with no `size`, **When** resolved, **Then** both axes fit its content, padding and slots.
2. **Given** a container with `at: [300, 200]` and no `anchor`, **When** resolved, **Then** the container is centered on (300, 200) and its children move with it.
3. **Given** a container with a fixed size and an anchor, **When** resolved, **Then** the anchor point of that fixed box is at `at`.

---

### User Story 4 - Agents discover and understand the anchor (Priority: P1)

An agent reads the generated schema, the reference page and the validator output, and learns the property, its values, defaults and which elements it affects. A wrong value produces a diagnostic that lists the valid values.

**Why this priority**: The audience is AI agents (Principle I) and documentation is part of done (Principle VIII, INV-Q5).

**Independent Test**: Write `anchor: [middle, top]`; the diagnostic names the bad value, its location, and the valid values. The documentation-coverage test fails if the property or any value lacks a reference entry and an executed example.

**Acceptance Scenarios**:

1. **Given** an unknown anchor value, **When** validated, **Then** one diagnostic gives the property path, the value, and the full list of valid values, and all other problems in the document are reported in the same pass (INV-I4).
2. **Given** an anchor of the wrong shape (not a pair), **When** validated, **Then** a diagnostic shows the correct form.
3. **Given** the published schema, **When** inspected, **Then** `anchor` appears on every element type with its allowed values and default.
4. **Given** a document, **When** parsed, serialized and parsed again, **Then** it is unchanged, and a default anchor or default size is not written out by canonical serialization (INV-M1).

---

### User Story 5 - Migration (Priority: P2)

An owner of existing diagrams reads a migration note that says exactly what changes (positioned elements move, unstyled boxes change color and width, new defaults in the built-in themes) and how to restore the old result (`anchor: [start, start]`, explicit sizes, or override the new tokens).

**Why this priority**: The change is breaking; existing examples, fixtures and snapshots must be re-derived and reviewed deliberately.

**Independent Test**: Every shipped example and geometry fixture either passes under the new rules or states the old behavior explicitly; the migration note lists each category of change.

**Acceptance Scenarios**:

1. **Given** the migration note, **When** read, **Then** it lists every changed default (fill, box width and height tokens, the meaning of `at`, spelling) and the one-line fix for each.
2. **Given** the migration note, **When** an author adds `anchor: [start, start]` to every positioned element of an old diagram, **Then** geometry equals the old geometry.

---

### User Story 6 - Containers wrap their content wherever it is (Priority: P1)

An author puts elements at any coordinates inside a container, including negative ones, and the container's box is simply the bounds of its content plus padding and slots. Adding an element to the left or top of the group grows the container that way; no other element needs a new coordinate, so a diff of an edited diagram is one added element (plus, at most, the container's own placement).

**Why this priority**: The owner asked for iteration to be cheap; with a centered default, untethered placement is only usable if containers wrap what is inside them.

**Independent Test**: Resolve a container with two children, then add a third at negative coordinates and check that the first two keep their offsets to each other and the container box grows to include the third.

**Acceptance Scenarios**:

1. **Given** a `fit` container with children at `[0, 0]` and `[300, 0]` (center anchors), **When** resolved, **Then** its width covers from the left edge of the first child to the right edge of the second plus padding, and nothing is outside it.
2. **Given** the same container with an added child at `[-200, 0]`, **When** resolved, **Then** the box grows to the left, the first two children keep the same positions relative to each other and to the box's right edge, and no `layout.overflow` warning is produced.
3. **Given** children far from the origin only (for example all at x between 500 and 900), **When** resolved, **Then** the box wraps them tightly (it is not stretched back to the origin).
4. **Given** a container with a fixed size on one axis and `fit` on the other, **When** resolved, **Then** only the `fit` axis wraps and pans; the fixed axis behaves as before, with `layout.overflow` for children outside it.
5. **Given** an element with no `at` in a container, **When** resolved, **Then** its anchor point is at the container's local origin (0, 0) and the container wraps it.
6. **Given** the diagram root, **When** resolved, **Then** it behaves exactly as today (canvas wraps content, margin, negative coordinates allowed).

---

### Edge Cases

- An element with no `at` in a fixed-size container: its anchor point sits at the container's content origin, so a center anchor hangs half outside; `layout.overflow` reports it, and the author fixes it with `at` or an anchor.
- A centered element near the origin lands at negative coordinates: allowed, reported by the existing overflow warning only when it leaves a parent's content box; the canvas already grows to include negative coordinates.
- Odd sizes: the half-size offset needs one documented rounding rule.
- A relative `size` (distance from the element's own position to a reference) when the anchor is not the start side of that axis: the position depends on the size and the size on the position; the behavior must be defined (a documented rule or a diagnostic), never an undefined cycle.
- `fill` and percent sizes with a center anchor: the size is resolved first, then the anchor offset is applied.
- Nested containers: the anchor is applied inside the parent's content box; the absolute position follows.
- Anchor on slot elements, on connectors (not allowed: connectors have no `at`), or on elements placed by a stack, flow or grid parent (accepted, ignored).
- A panning container with `min-size`/`max-size`: the clamp applies after wrapping, and the content keeps its offset from the start edge. An empty container wraps nothing: its size is its padding and slots.
- An inline `tokens` override of the new size tokens, and a diagram that sets a box `size` on one axis only.

## Requirements *(mandatory)*

### Functional Requirements

**Element anchor**

- **FR-001**: Every placeable element type (box, text, container) MUST accept an optional `anchor`, a pair `[h, v]` of two values, horizontal then vertical, each `start`, `center` or `end` (`start` is left or top, `end` is right or bottom), naming the point of the element that is placed at `at`.
- **FR-002**: When `anchor` is absent it MUST behave as center horizontally and center vertically for every element type.
- **FR-003**: For an element with `at`, resolution MUST place the element so that its anchor point (after its size is known) coincides with the resolved `at`, for all nine combinations.
- **FR-004**: The center offset on an axis is half the element's size; rounding MUST be exact, deterministic and documented, and result in the same box on every platform (INV-D1).
- **FR-005**: `at` values written in any existing value form (fixed, percent, relative to a reference plus offset) MUST keep their meaning as a coordinate; only what that coordinate refers to (the anchor point) changes.
- **FR-006**: An element with no `at` MUST be placed as if its `at` were the container's local origin `[0, 0]`, using its own anchor. The anchor MUST have no effect on elements whose position comes from a stack, flow or grid parent; validation MUST NOT reject an `anchor` there, and the reference MUST say that it is ignored.
- **FR-007**: Anchoring MUST NOT change an element's size, its content layout, or connector attachment anchors, and MUST NOT introduce a layout cycle; every size/position combination MUST resolve or report a defined diagnostic (INV-M2).
- **FR-008**: `anchor` MUST NOT be a style property; it is element placement data, like `at` and `size`. Selectors, classes and themes cannot set it.

**Default sizes and color**

- **FR-009**: A box with no `size` MUST get its default width and default height from the active theme stack. The default theme's width is 160 and its height is `fit`; the `compact` override's width is 120 and its height remains `fit`.
- **FR-010**: Defaults apply per axis only when the element's own `size` is absent. An explicit `size` (including `fit`, `auto` and `fill`) MUST override the theme on the axis it names; `auto` means `fit` on a box (it does not mean "use the theme default"); the other axis keeps its own rule.
- **FR-011**: A container with no `size` MUST be `fit` on both axes, in every theme. The container default is not a theme value in this version.
- **FR-012**: A `text` element's default size is unchanged (it fits its measured text).
- **FR-013**: The default and override themes MUST publish the default box width and height as named tokens in a new `size` token namespace (`size.box.width`, `size.box.height`; a number or `fit`), listed in the token listing with kind, value and purpose, so agents can discover and override them with `tokens:` in a diagram.
- **FR-014**: An unstyled box MUST use the blue palette: the blue fill and its matching ink as text color, replacing the neutral gray default of 003. The gray palette entry remains available by name. Text/fill contrast MUST be at least 4.5:1, and `vivid` and `night` MUST still produce legible, consistent boxes.
- **FR-015**: A box whose text does not fit its width MUST wrap (using the existing wrapping rules), never be clipped, and its fitted height MUST include the wrapped lines.
- **FR-016**: A box with no text and no `size` MUST still resolve to the default width and the padding-only height; it MUST NOT collapse to zero width.

**Themes and compatibility**

- **FR-017**: The new defaults MUST be made by editing the built-in themes in place. Each built-in has exactly one version, `@1` (`default@1`, `compact@1`, `vivid@1`, `night@1`); the `@2` documents and the superseded `@1` content are removed, and no reference to `@2` remains anywhere except in the migration note. 004 FR-004's requirement to keep old pins available is withdrawn while the product is in development.
- **FR-018**: The new theme versions MUST keep every other value of the current versions unchanged unless this spec says otherwise.

**Spelling (en-US)**

- **FR-028**: Every keyword, enum value, property name, token namespace and name, built-in class, connector anchor name, diagnostic code and message, schema text, example and documentation page MUST use en-US spelling. The old spellings (`centre`, `colour`, `grey`, and any other British variant found by the migration inventory) MUST NOT remain anywhere in the format surface, and prose and code comments MUST be converted too.
- **FR-029**: A document that still uses an old spelling MUST fail validation with a diagnostic whose hint names the new spelling. Old spellings are not accepted as aliases, so the canonical form stays unique (INV-M1).
- **FR-030**: `AGENTS.md` MUST state that all spelling is en-US, for code, comments, docs and format keywords.
- **FR-031**: A check in the test suite MUST fail when an old spelling reappears in the format surface (schemas, built-in themes, examples, generated reference), so the rule cannot rot (INV-Q4).
- **FR-032**: The migration note MUST list every renamed keyword, token namespace, token name, class and anchor name.

**Panning containers**

- **FR-033**: On each axis where a container's size is `fit`, its box MUST be the tight bounds of its content on that axis (the union of its explicitly positioned children's boxes, including negative coordinates, and its in-flow children's arrangement, which already includes their margins) plus padding and reserved slot space. The container's local origin, the point `[0, 0]` of the coordinates its children use, MAY lie outside the box.
- **FR-034**: On an axis where the container's size is fixed, `fill` or a percentage, the container MUST NOT pan: its local origin is its content-box corner as today, and a child outside it MUST still be reported with `layout.overflow` unless `clip` is set.
- **FR-035**: Child coordinates MUST be unaffected by panning: a child's `at` is always measured from the local origin, so adding, moving or removing one element never changes the resolved relative offsets of the other elements.
- **FR-036**: No `layout.overflow` warning is produced on a panned axis. A child whose position or size on a panned axis is a relative reference to an element **outside** the container (or to the container or an ancestor) MUST be reported as `layout.cycle` with a hint (give the container a fixed size on that axis, or use fixed coordinates), because its position and the container's origin would depend on each other. A reference to an element inside the same container (a sibling or its descendant) MUST work.
- **FR-037**: The container's own placement (`at` plus `anchor`) applies to its box; the resolved geometry MUST publish, per container, the local origin in diagram space so that tools and tests can verify FR-035.
- **FR-042**: A container with no `layout`, and the diagram root, MUST default to auto-layout `flow`, direction `row`. Children with `at` are removed from the flow and placed by `at` and `anchor`; `mode: none` remains available explicitly. (Owner decision after the first implementation pass; amends FR-006.)
- **FR-043**: In `stack` and `flow` layouts (including the default), the gap between two consecutive siblings MUST grow, per pair, to fit the label of a connector that joins their facing sides, so the label is never squeezed between the elements (see `contracts/connector-gap.md`). Owner decisions: per pair, facing sides only.
- **FR-044**: The authored order of `elements` and of a container's `children` MUST be preserved by the model and by the canonical form, and MUST be the order of children in `stack`, `flow` and `grid` layouts, after an explicit `order`. (Owner-approved audit item D1; amends 001 canonical-form rule 2.)
- **FR-045**: The diagram root MUST lay out like an unstyled container: it takes the theme's `container` `gap` (not its padding or visual style), so unplaced elements are spaced like a container's children. (Audit D2.)
- **FR-046**: A `fill` size on one axis of a `stack` or `flow` child whose other axis fits its content MUST resolve without a `layout.cycle`: the filled axis is the parent's content size (cross axis; the widest sibling when the parent fits) or an equal share of the space the other siblings leave (main axis). (Audit D3.)
- **FR-047**: Layout cycle diagnostics MUST name the root as "the diagram" and their hint MUST name the usual remedies, including a fixed `canvas.size`. (Audit D6.)
- **FR-048**: A `diamond` box's text area MUST be its inscribed rectangle, half the width by half the height, less padding. A `fit` axis sizes the diamond to twice its text plus padding, text wraps at half the width, and `layout.text_overflow` is judged against the half-height. (Exercise finding: hand-sizing decision diamonds.)
- **FR-049**: A box inside a container that carries a color class (`gray`, `blue`, `indigo`, `violet`, `green`, `amber`, `rose`) and has no color class of its own MUST take the theme's surface color (`color.canvas` fill, `color.text` ink), so it stays distinguishable from the container. A box that names a color class keeps it, and boxes in unclassed containers keep the default blue. (Exercise finding: default blue boxes vanished inside a blue container.)
- **FR-050**: A `cylinder` box MUST render as a single filled silhouette, with no unfilled region at its top, and MUST show its end face (a lightened ellipse, or a faint shade on a near-white fill) even when it has no stroke. (Bug: a second contour wound the other way cancelled the fill and left a hole.)
- **FR-051**: A new box shape `cylinder-horizontal` MUST exist: a cylinder lying on its side, caps left and right, publishing the side, corner and `center` anchors plus `left-center` and `right-center` (the centers of its end ellipses) in place of `top-center` and `bottom-center`; `side@f` points follow its outline. The cap half-width is `round(min(w, h) / 6)`, as for `cylinder`.
- **FR-052**: A connector end written on a cylinder's visible end face (`top-center` of `cylinder`, `left-center` of `cylinder-horizontal`) MUST land at the center of that face. An end written on the far cap (`bottom-center`, `right-center`) would be inside the plain body, so it MUST land on the outline, at the middle of the side the anchor names. In an `at` every cap-center anchor is still the center of its cap ellipse. (Bug: arrows to the far cap ended inside the body.)
- **FR-053**: A cylinder's text MUST be centered in the body beside its end face, not in the whole box: the box less the two cap half-sizes on the cap axis, measured from the face side. A `fit` size on the cap axis MUST leave room for the caps, text MUST wrap inside the body of a `cylinder-horizontal`, and `layout.text_overflow` MUST be judged against the body of a `cylinder`. (Bug: text sat too high, overlapping the top face.)
- **FR-054**: Boxes with a cylinder shape MUST pad less than other boxes by default (`$space.2` rather than `$space.3`), through the implicit class `shape-<shape>` that every box carries, so a short cylinder still holds a line of text.
- **FR-055**: A connector label MUST be readable without a background fill. The connector line is cut (not painted over) where the label sits: no stroke is drawn inside the label box grown by the connector style property `label.padding` (a length, default `$space.1`) on every side. Nothing is painted behind the label, so it never covers a box, a container or its tint. The cut applies to the label's own connector line only, not to its markers; the published label boxes do not change.
- **FR-056**: A container slot whose theme layout sets `direction: column` MUST show its text vertically, turned a quarter turn counterclockwise so it reads from bottom to top, as the header of a swim lane does. The slot's natural thickness and length swap with the text's width and height, and the published `slots[name].text` carries `rotate: 270` (omitted when the text is not turned); its `at`, together with the turned block's width (the text height) and height (the text width), is the rectangle the turned text covers. The built-in `lane` header MUST read vertically and be centered along the lane, so a `lane` container is a working swim lane.
- **FR-057**: `route.crosses_element` MUST NOT be raised for a container the connector merely passes through (a connector leaving one swim lane for another), only for non-container elements it crosses. A connector across the children of a container still warns for each child.
- **FR-058**: `layout.overflow` MUST state, in its message, the extent the child occupies on each axis and the size of the content box it overflows, in diagram units, so one reading of the warning is enough to fix the layout.
- **FR-059**: The documentation and the `boxscape-format` skill MUST explain that `at` is measured in the parent's content box (inside its padding and below or beside its slot bands), that a percent `at` such as `[x, "50%"]` centers a child across a container whatever its size, and show a swim-lane diagram as an executed example.
- **FR-060**: A container's slot bands (titles, headers, footers) MUST sit against its border edge, inset only by the slot's own padding, not inside the container's padding. On an edge that has slots, the content box starts at the larger of the container's padding and the thickness the slots reserve there; on other edges the padding applies as before. A `fit` container is at least as wide (or tall) as its widest (or tallest) slot band needs, without adding the container's padding to that. With zero container padding every number is unchanged.
- **FR-038**: The existing `layout.align` and `layout.justify` are the child alignment properties; this feature adds no new one and MUST document them as such (with the new spelling `center`).

**Validation, schema, canonical form**

- **FR-019**: Validation MUST reject an `anchor` that is not a pair or contains an unknown value, with a stable error code, the property path, the offending value and the valid values as hint, and MUST report all problems of the document in one pass (INV-C2, INV-I4).
- **FR-020**: The published JSON Schema MUST describe `anchor` on every placeable element type, regenerated from code (INV-C1).
- **FR-021**: Canonical serialization MUST write `anchor` directly after `at` and MUST preserve a written `anchor` and MUST be lossless on round trip (INV-M1). Whether a written value equal to the default is kept or dropped MUST be decided once and documented, and the decision MUST hold for `size` as well.
- **FR-022**: The proptest generators MUST produce anchors so the round-trip property covers them.

**Additional rules found by review**

- **FR-039**: `anchor` MUST be rejected on slot elements and connectors (they have no `at`) with `schema.unknown_property` and a hint saying that placement belongs to the owning container or the connector's own properties.
- **FR-040**: A relative size (a size given as a reference to another element's coordinate) MUST be measured from the element's `at` coordinate on that axis (or 0 without `at`), independent of the anchor, never below 0, so it cannot form a cycle with the position.
- **FR-041**: The feature MUST preserve INV-M1, INV-M2, INV-M5, INV-D1, INV-C1 and INV-Q5; the plan's constitution check and the tests name them.

**Documentation and examples (Principle VIII, INV-Q4, INV-Q5)**

- **FR-023**: The file-format reference MUST document: the `anchor` property, each value and the default, the interaction with `at` value forms, sizes, nested containers and auto-layout parents, the rounding rule, the diagnostics, and the new tokens. Each has a working example in `examples/`, executed by tests and published with a rendered image.
- **FR-024**: A documentation-coverage test MUST fail while the property, any of its values, any new token, or any new diagnostic code lacks a reference entry or example.
- **FR-025**: README, the website pages, the quickstart, the format skill (`boxscape-format`) and every existing mention of `at` meaning "top-left" MUST be updated in the same change; a grep for the old meaning MUST find nothing stale.
- **FR-026**: A migration note MUST list: every behavioral change, which examples/fixtures/snapshots changed and why, and how to get the old result.
- **FR-027**: Existing geometry fixtures, examples and snapshots that change MUST be re-derived by hand from the rules (not regenerated from the implementation) and each image change MUST be reviewed individually.

### Key Entities

- **Element anchor**: a pair (horizontal, vertical) held by an element; it selects which point of the element's own box sits at `at`. It is a property of the element, never of a theme.
- **Anchor point**: the point of the resolved box the element anchor selects (a corner, an edge midpoint, or the center).
- **Default box size**: a pair of theme-supplied values (width, height) used for a box on each axis where it has no `size`.
- **Built-in theme reference**: the versioned name (`boxscape/default@1`) by which a diagram selects a built-in theme.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every one of the nine anchor values, the resolved anchor point equals `at` exactly across a documented set of boxes (even, odd and fractional sizes), with zero mismatches.
- **SC-002**: A diagram of unstyled boxes with differing text lengths resolves to boxes of identical width (160, or 120 under `compact`) and blue fills, with no `size` or class written.
- **SC-003**: Every changed example, fixture and snapshot is listed in the migration note and individually reviewed; none is accepted in bulk.
- **SC-004**: A published example centers an element on a point with a single `at` and no `anchor` or size arithmetic, and its expected geometry has the element's center exactly at that point.
- **SC-005**: 100% of the new property's values, tokens and diagnostic codes have a reference entry and an executed example, enforced by the coverage test (INV-Q5).
- **SC-006**: Resolving the same document twice, on different platforms, gives byte-identical geometry and images (INV-D1).
- **SC-007**: Adding one element at negative coordinates to a container changes the resolved geometry of no other element relative to the container's local origin, shown by a fixture and a published example.
- **SC-008**: All quality gates, schema-drift check and the website build pass.

## Assumptions

- The property name is `anchor` (the owner's word); the clash with connector anchors is handled by terminology in the documentation.
- Anchor is placement data. Stack, flow and grid parents decide the position of their auto-laid-out children and the anchor does not change that; the existing `align` and `justify` already align them and are unchanged except for spelling.
- Container default size stays `[fit, fit]` with no theme token in this version (the owner said "probably").
- Only the box width and height become theme values. Other defaults stay as they are.
- The CLI and MCP surfaces gain no new flags or tools; they pick the change up through the core, so CLI/MCP parity (INV-C5) is unaffected.
- Pre-1.0: a breaking change is acceptable when versioned and noted (Constitution, Governance).
- The `compact` override changes only the box width among the sizes (to 120); its other values are unchanged.
