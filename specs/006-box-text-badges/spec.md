# Feature Specification: Box Text Zones and Badges

**Feature Branch**: `006-box-text-badges`

**Created**: 2026-12-18

**Status**: Draft

**Input**: User description: "Box text zones and badges. A box's `text` accepts either a string (unchanged: it means center) or a map from position to string, so one box can carry text in several places. Position keys are the nine anchor names a rectangle already has, never start/end. A new box property `badge` works the same way but is a decoration: default position top-right, centered on the outline so it straddles the edge, not part of fit sizing, its own themed look, a color per badge, included in the canvas bounds, a warning when it covers the box's text. A connector attached to an anchor that has a badge takes the badge into account. Phase it: badge with a string first, then the map form for both, then text zone fit sizing."

## Overview

A box today carries exactly one piece of text, centered. Real diagrams want more on one box: a title in a corner and a caption underneath, a status in one corner and a name in the middle, a count on the edge of a service. Authors currently fake this with extra `text` elements placed by hand, which breaks when the box moves or resizes.

This feature adds two related things to the `box` element:

1. **Text zones.** `text` may be a plain string (as today: centered) or a map from a **position** to a string, or to a mapping `{text, class, style}` when one zone needs its own look (a smaller, muted caption in a corner, say), so one box shows text in several places at once. Positions are the nine names a rectangle already uses for its anchors: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`. `size: fit` makes room for every text.
2. **Badges.** A new property `badge` is a small decoration (a count, a status, a label) that sits **on the box's outline**, centered on an anchor point, so it straddles the edge like a notification dot. It has its own themed look, can be given its own color, does not take part in fit sizing, and a connector that attaches at a badged anchor ends at the badge instead of running under it.

Terminology: a **position** names a place in or on a box and is one of the nine anchor names (the same names connectors use for attachment points; not the `start`/`end` pair vocabulary of the element `anchor`). A **text zone** is the text at one inside position. A **badge** is a decoration at one outline position.

It continues from 005 (element anchors, themes, geometry resolution). It relates to the numbered markers and table-cell badges planned in 001 (FR-030d, FR-031a): those are **not built**, and the badge defined here is the primitive they can reuse. Nothing in this feature builds them.

Out of scope: badges on containers, `text` elements or tables; icons; lead-lines and numbered legends (001 FR-030d, FR-030g); rich or wrapped badge text.

The feature is **additive**: a plain `text: Foo` and every existing diagram resolve and render exactly as before. It is delivered in three phases, each shippable on its own: (1) a badge with a string value, (2) the map form for `badge` and `text`, (3) fit sizing for text zones.

## Clarifications

### Session 2026-12-18

- Q: Which vocabulary names a position? → A: The nine anchor names (`top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`), because agents already know them from connector attachment. The `start`/`end` words stay with the element `anchor` pair only. (Owner's first idea was start-start / center-end; the owner agreed to the anchor names after the trade-off was explained.)
- Q: Are `text` and `badge` the same mechanism? → A: They share the string-or-map value and the position names, and differ in meaning (owner): `text` is inside content and defaults to `center`; `badge` is a decoration and defaults to the top-right (end of the horizontal axis, start of the vertical).
- Q: Where does a badge sit? → A: Centered on the outline point of its position, so it straddles the box edge (owner: "collapse into (or maybe over) the sides"). Straddling is the only placement in this version.
- Q: What do the badge positions of a non-rectangular shape look like? → A: Exactly the anchors the shape has on its outline (a rectangle: eight outline points; a diamond or ellipse: its four tips; cylinders: their own). A position the shape does not have is an error with the valid list in the hint, the same style as an unknown connector anchor.
- Q: Does a connector attach to the box or the badge? → A: The attachment point stays on the box's anchor; if a badge covers it, the connector ends at the badge's outline instead of running under it (owner: "its anchor should probably take the badge into account").
- Q: Colors? → A: Each badge can carry its own color (owner). The default is the theme's badge color; a badge in the map form may also be written as a mapping with its text and a hue class, see FR-009.
- Q: Existing "badge" concepts? → A: 001 plans numbered markers (FR-030d) and a table-cell badge (FR-031a) but builds neither; they do not conflict, and they may later be defined in terms of this badge. The word "marker" is already taken by connector end markers, so this feature does not use it.
- Q: How does an author give one badge its own color? → A: A badge value is a string, or a mapping `{text, class, style}` "to keep options open" (owner): `class` is the list of hue classes an element takes, and `style` is a mapping of style properties (for example `fill`, `text.color`) applied to that badge only, as an element's own `style` is. Only `text` is required.
- Q: On a box with rounded corners, which point does a corner badge center on? → A: The point on the actual outline: the 45-degree point of the rounded corner arc (for a sharp rectangle, the corner itself), so a badge always straddles the drawn edge. The side positions (`top`, `right`, `bottom`, `left`) are the midpoints of the sides.
- Q: Is a badge painted above neighboring elements? → A: Yes. All badges are painted after all elements (above everything, in the order of their boxes), so a neighbor or a later sibling never hides one; the paint order of everything else is unchanged.
- Q: Which property sets the gap between texts that share a row or column? → A: A new box style property `text.gap` (a length of at least 0), default `$space.2` (8) in the built-in themes and the `compact` token set tighter, named for what it does so it is not confused with a container's layout `gap`.
- Q: How wide may each text in a shared row be, and how is it aligned? → A: By column: left-column texts are left-aligned, center texts centered, right-column texts right-aligned (the box's `text.align` no longer applies to the placement of a zone, only to the lines inside a wrapped zone). Each text keeps its natural width, but never wider than the row's content width minus the other texts of that row and the gaps between them; a text that still does not fit wraps at that width, and the existing text-overflow warning fires if it cannot. A row's height is its tallest text.

### Session 2026-12-18 (second pass)

- Q: In what order are positions written in the canonical form of a `text` or `badge` map? → A: Reading order: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`, regardless of the order the author wrote them, so two equal boxes have one canonical text.
- Q: Does the published `texts` map include the `center` entry? → A: Yes. When the map form is used, `texts` lists every position that has text, `center` included, and `text` keeps the center text as well, so readers of either field are served; a plain string produces `text` only.
- Q: Does a connector passing through another box's badge warn? → A: Yes, like a box: a badge is part of its element, so a connector whose route crosses a badge's pill (other than the one ending at it, and other than connectors attached to that element) raises the existing `route.crosses_element` naming the element; the message says it is the badge at that position.
- Q: May badge text contain a line break? → A: No: a badge is always one line; a line break in its text is a validation error with a hint to shorten it, which keeps the pill a true pill.

### Session 2026-12-18 (third pass)

- Q: Can a text zone carry its own look, as a badge can? → A: Yes (owner: "we might want end-end to be smaller and muted"). A value in the `text` map is a string, or a mapping `{text, class, style}` exactly as a badge value is (FR-009); only `text` is required, `class` is a list of classes as on an element, and `style` is a mapping of the text style properties (font size, weight, family, line height, text color, opacity). This reverses the earlier decision that every zone inherits the box's text style. A mapping with only `text` canonicalizes to the plain string; a map of only `center: X` still canonicalizes to `X`.
- Q: Do the built-in themes provide ready-made text classes? → A: Yes, two (owner): `muted` (the muted text color, `$color.text-muted`) and `small` (a smaller text size, one step below the default), so `{text: v2, class: [muted, small]}` works with no `style` and follows theme changes. They are ordinary classes, defined in the base theme and inherited by every built-in theme; they work on a zone, a badge, or a whole element.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A badge on a box (Priority: P1)

An author puts a short label on the edge of a box: `badge: "3"` on a service box shows a small pill straddling the top-right corner. It reads at a glance, looks right with no styling, and moves with the box.

**Why this priority**: It is the smallest slice that delivers value on its own, and the properties, theme look, geometry output and connector behavior it introduces are reused by every later story.

**Independent Test**: Resolve and render a box with `badge: "3"` and check the pill's position (centered on the top-right corner of the box), that the box's size and neighbors are unchanged, that the canvas grows to include the badge, and that the published geometry lists the badge.

**Acceptance Scenarios**:

1. **Given** a box 160 x 40 at the origin with `badge: "3"`, **When** resolved, **Then** the badge's rectangle is centered on the box's top-right corner and the box's own rectangle is unchanged.
2. **Given** a badge on the box at the canvas edge, **When** the canvas is `auto`, **Then** it includes the whole badge, so nothing is cropped.
3. **Given** a connector attached to `box.top-right` where that box has a badge, **When** resolved, **Then** the connector ends at the badge's outline, on the side it approaches from, and not under it.
4. **Given** two boxes that differ only by one having a badge, **When** each is `size: fit`, **Then** their sizes are equal.
5. **Given** a badge whose text overlaps the box's own text block, **When** resolved, **Then** a warning names the box and the badge.
6. **Given** a badge on a diamond at a position the diamond does not have (`top-left`), **When** validated, **Then** an error names the position, lists the diamond's valid positions, and says how to fix it.

---

### User Story 2 - Several texts and several badges per box (Priority: P1)

An author writes `text: {top-left: Title, bottom: Caption}` and `badge: {top-right: "3", bottom-left: NEW}`, and gets text in each place and each badge on its own point. A plain `text: Foo` still means a centered text, and a map with only `center` is the same document as the plain string.

**Why this priority**: It is the owner's headline request (text in multiple places at once) and makes badges able to mark more than one point.

**Independent Test**: Resolve a box whose `text` is a map and check each text block's position; round-trip a map with only `center` and confirm it serializes to the plain string.

**Acceptance Scenarios**:

1. **Given** `text: {top-left: Title, bottom: Caption}` on a 200 x 100 box, **When** resolved, **Then** `Title` sits in the top-left of the content area and `Caption` is centered at the bottom, each inside the padding.
2. **Given** `text: {center: Foo}`, **When** canonicalized, **Then** the result is `text: Foo`; and `text: Foo` resolves identically to `text: {center: Foo}`.
3. **Given** a diamond with `text: {top-left: x}`, **When** validated, **Then** an error says a diamond takes only `center`, with the valid list in the hint.
4. **Given** a key that is not one of the nine position names (for example `start-start`), **When** validated, **Then** the error lists the nine names and notes that `start`/`end` belong to the element `anchor`.
5. **Given** `badge: {top-right: "3", bottom-left: NEW}`, **When** resolved, **Then** two badges are published, each centered on its own outline point.
6. **Given** `text: {center: Name, bottom-right: {text: v2, style: {font.size: 10, text.color: $color.text-muted}}}`, **When** resolved, **Then** `Name` keeps the box's text style and `v2` is drawn smaller and muted in the bottom-right, each measured at its own size; and `{text: v2, class: [muted, small]}` draws the same with no `style`.
7. **Given** a zone `style` that sets `fill`, **When** validated, **Then** an error says a zone accepts only text style properties and lists them.

---

### User Story 3 - Fit sizing makes room for every text (Priority: P2)

An author leaves a box `size: fit` and puts a title in one corner and a caption below. The box is as wide and tall as needed for every text plus padding and a gap, a centered text stays centered, and nothing overlaps.

**Why this priority**: Without it a fit box with several texts overlaps or clips them and the author must size it by hand, which defeats the feature. It is last because it builds on the zones of Story 2.

**Independent Test**: Resolve fit boxes with different zone combinations against hand-derived sizes: a lone corner text, a corner text plus a bottom caption, left and right texts in one row, and a center text beside a side text.

**Acceptance Scenarios**:

1. **Given** `text: {top-left: Title, bottom: Caption}` and `size: fit`, **When** resolved, **Then** the width is at least the widest of the two texts plus padding and the height is the two lines plus padding plus the gap between them.
2. **Given** a left text and a right text in the same row, **When** fit, **Then** the width holds both plus a gap between them.
3. **Given** a center text and a left text in the same row, **When** fit, **Then** the center text is still centered in the box, and the width is large enough that it does not touch the left text.
4. **Given** `text: {top-left: Title}` alone and `size: fit`, **When** resolved, **Then** the width is padding + the text + one gap + padding and the height is padding + the line + one gap + padding, so there is extra space to the right of and below the text (the padding looks uneven, as intended); the same text at `center` adds no extra gap.
5. **Given** a fixed-size box too small for its texts, **When** resolved, **Then** the existing text-overflow warning names the box.

---

### User Story 4 - Agents discover and understand it (Priority: P2)

An agent reading the format reference, the guide and the `boxscape-format` skill can write both forms of `text` and `badge` correctly the first time, with an executed example of each.

**Why this priority**: The format is read by agents; undocumented positions or defaults cause wrong diagrams (Constitution Principle VIII).

**Independent Test**: The documentation-coverage test fails while any new property, position, diagnostic code, theme property or token lacks a reference entry and an executed example.

**Acceptance Scenarios**:

1. **Given** the generated reference, **When** read, **Then** every position name, both defaults (`text` center, `badge` top-right), every new diagnostic code and every new style property has an entry.
2. **Given** the guide, **When** read, **Then** it shows a box with several texts, a box with badges of different colors, and a connector ending at a badge, each as an executed example.

---

### Edge Cases

- A badge and a text at the same position: both are shown; the badge sits on the outline and the text inside, and the overlap warning applies only when the badge covers the text block.
- `center` as a badge position: not an outline point, so it is rejected with the valid outline positions listed.
- A badge at a corner of a box with rounded corners: it is centered on the 45-degree point of the corner arc (FR-008), so it always touches the drawn outline; the geometry fixtures state the arithmetic.
- A badge or text with an empty string: rejected like any empty text, with a hint.
- Very long badge text: a badge does not wrap; it grows. The existing text and size limits bound it.
- A badge hanging outside a container that clips: it is clipped with the box, like any other drawn part of the box.
- Several connectors on the same side of a badged corner: each ends at the badge's outline; the spacing rules for ends on one side are unchanged.
- A lone corner or edge text (for example only `top-left`, or only `bottom`) in a fit box: the extra gap on the opposite side of its axis is kept even though no other text needs it, so the box looks roomier on that side. This is intended; an author who wants even padding writes the text at `center`.
- A box with a map `text` and `size: fit` on one axis only: only that axis grows to fit.
- `text` given as a map with zero entries: rejected; at least one position is required.
- A badge in a theme with `compact` or custom sizes: it follows the theme's badge properties.

## Requirements *(mandatory)*

### Functional Requirements

**Text value forms (Phase 2)**

- **FR-001**: A `box`'s `text` MUST accept either a string or a map from position to a zone value. A string means the `center` position; a map holds one or more positions, each given at most once. A zone value is a string, or a mapping `{text, class, style}` (FR-025).
- **FR-002**: A position key MUST be one of `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`. Any other key, including `start`/`end` forms, MUST be a validation error that lists the nine names.
- **FR-003**: Which positions a shape accepts for `text` MUST be: all nine for `rectangle`, `rounded`, `cylinder` and `cylinder-horizontal` (the zones lie inside the body, per the cylinder text rule); `center` only for `diamond` and `ellipse`. A position the shape does not accept MUST be a validation error with the valid list in its hint.
- **FR-004**: A map whose only entry is `center` with a plain string (or a mapping with only `text`) MUST canonicalize to the plain string, and a plain string MUST resolve and render exactly as the `{center: …}` map does, so a document has one canonical form. In the canonical form the entries of a map are written in reading order: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`.
- **FR-005**: An empty map, or an empty string value inside a map or a badge, MUST be a validation error with a hint. A plain `text: ""` keeps the meaning it always had (no visible text) so existing documents are unchanged (SC-005).

**Badges (Phase 1, map form Phase 2)**

- **FR-006**: A `box` MUST accept an optional `badge`: a string (a badge at the default position, top-right) or, in Phase 2, a map from position to string. The same position names as FR-002 apply.
- **FR-007**: The positions a shape accepts for `badge` MUST be: for `rectangle` and `rounded`, the eight outline positions (not `center`); for `diamond`, `ellipse`, `cylinder` and `cylinder-horizontal`, `top`, `right`, `bottom` and `left` only (their outline midpoints; a cylinder's bounding corners are not on its outline). Any other position (including `center`) MUST be a validation error with the valid list in its hint, in the same style as an unknown connector anchor.
- **FR-008**: A badge MUST be centered on the outline point of its position, so it straddles the box's edge: a side position is the midpoint of that side, and a corner position is the point on the drawn outline at 45 degrees (the box's corner itself when the radius is 0; for a corner radius `r` it is the point `r x (1 - cos 45 degrees)` in from each side, about `0.293 r`). The box's own rectangle and size are unchanged by a badge.
- **FR-009**: Each badge MUST be able to carry its own look. A badge value is a string, or a mapping `{text, class, style}`: `text` (required) is the badge text, `class` is the list of hue classes an element already accepts (`blue`, `rose`, …), and `style` is a mapping of badge style properties (the properties of the badge look in FR-010, such as `fill`, `text.color`, `font.size`, `padding`, `radius`) applied to that badge only. With no `class` or `style` the badge takes the theme's badge look. A badge's class and style never change the box's own.
- **FR-010**: A badge MUST have its own themed look: a pill (fully rounded) with a fill, text color, padding, radius and text size, given by theme rules that select the badge as a part of a box (`box::badge`, with classes such as `.rose::badge`), using existing style properties and no new ones. The built-in themes MUST define this look so a badge with no styling is readable, including the hue classes on a badge; a diagram's `styles` and `tokens` MAY override it like any other style.
- **FR-011**: A badge's text MUST be a single line and MUST NOT wrap; a line break in it is a validation error with a hint to shorten the text. The pill is as wide as the text plus its padding.
- **FR-012**: A badge MUST NOT take part in fit sizing: two boxes that differ only by a badge resolve to equal sizes and positions, and layout (flow, stack, grid) ignores it.
- **FR-013**: The canvas bounds (`canvas.size: auto`) MUST include every badge so none is cropped.
- **FR-014**: A warning MUST be raised, naming the box and the badge position, when a badge's rectangle overlaps the box's own text block.
- **FR-014a**: Badges MUST be painted after every element, so no element, whatever its `z` or position in the file, covers a badge. Badges are painted in the order of their boxes (and, within a box, in the order of the positions: `top-left`, `top`, `top-right`, `left`, `right`, `bottom-left`, `bottom`, `bottom-right`), and a connector is drawn under badges.

**Connectors and badges**

- **FR-015**: A connector attached to an anchor on which the box has a badge MUST end at the badge's outline (on the side the connector approaches from) instead of at the anchor point under it. The same applies when a spaced or fractional attachment on a side lands inside a badge's rectangle.
- **FR-016**: The anchor name, the spacing of ends along a side, and the box's published anchors MUST be unchanged by a badge; only the drawn end of the connector and its published route end move.
- **FR-016a**: A connector route that crosses a badge's pill, where the connector is not attached to the badge's element, MUST raise the existing `route.crosses_element` warning naming the element and the badge position; ends attached to the element (FR-015) and the element's ancestors are exempt, as for boxes.

**Text zone placement and fit (Phase 3)**

- **FR-017**: Each text zone MUST be placed at its position inside the box's content area (inside the padding): left-column texts left-aligned, `center` texts centered and right-column texts right-aligned horizontally; top, middle and bottom rows vertically. A text keeps its natural width but never exceeds the row's content width minus the other texts in that row and the gaps between them, wrapping at that width when it is longer; the box's `text.align` applies only to the lines inside a wrapped zone. A row's height is its tallest text.
- **FR-018**: `size: fit` MUST size the box to hold every zone plus the box padding and a gap between texts that share a row or a column. The gap is the box style property `text.gap` (a length of at least 0, default `$space.2`), set by a theme rule, `styles` or the box's own `style`. A text that is not centered on an axis also reserves one gap on the opposite side of that axis (a text only in `top-left` leaves one extra gap to its right and one below it), so the padding around a lone corner text is deliberately uneven; this is the expected result, not a defect.
- **FR-019**: A `center` text MUST stay centered in the box even when a left or right text shares its row; the width MUST then be at least `2 x max(left, right) + center + 2 x gap`.
- **FR-020**: On a fixed-size axis the existing text-overflow warning MUST apply to any zone that does not fit.

**Geometry output and documentation**

- **FR-021**: Resolved geometry MUST publish, additively and only when used, a `texts` map keyed by position (each entry the text block) when the map form of `text` is used, and a `badges` map keyed by position (each entry the pill rectangle and its text block) for every badge. The existing `text` field keeps the center text, so documents that do not use the new forms produce byte-identical output. When used, `texts` lists every position that has text, `center` included.
- **FR-022**: Every new property, position, theme property, token and diagnostic code MUST have a reference entry and an executed example, and the format skill (`boxscape-format`) and the guide MUST describe both forms of `text` and `badge`, the defaults, which positions each shape accepts, and how connectors meet badges (Constitution Principle VIII).
- **FR-023**: New diagnostic codes MUST be stable, documented with hints, and each MUST appear in the generated error reference with an executed example.
- **FR-024**: The resolved geometry and rendering MUST remain deterministic and bounded for untrusted input: badge and text counts per box are bounded by the number of positions, and text lengths by the existing limits (INV-D1, Principle VI).
- **FR-025**: A text zone's `{text, class, style}` mapping MUST work as a badge's does (FR-009): `text` is required; `class` is a list of classes as on an element, which theme rules can target; `style` is a mapping of text style properties (`font.size`, `font.weight`, `font.family`, `line.height`, `text.color`, `opacity`) applied to that zone only. A zone's own style takes part in measurement: a zone with a smaller `font.size` is measured and fitted at that size (FR-018, FR-019). Box properties such as `fill`, `stroke` or `padding` are not accepted in a zone's `style` and are a validation error with a hint. The built-in themes give zones a default look with no class or style (the box's own text style). The built-in themes MUST define two classes for this, `muted` (text color `$color.text-muted`) and `small` (a smaller font size, one step below the default text size), usable on a zone, a badge or any element; both are documented with executed examples.

### Key Entities

- **Position**: one of the nine anchor names; the key of a text zone or a badge.
- **Text zone**: the text shown at one inside position of a box, with an optional class and style of its own.
- **Badge**: a decoration at one outline position of a box: its text, its position, an optional color, the pill rectangle it resolves to.
- **Badge style**: the theme rules that select a badge (`box::badge`) and give it its look.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For every box shape, a badge at every position the shape accepts is centered on that position's outline point exactly (zero mismatches across a documented set of boxes, including odd and fractional sizes), and every other position yields an error.
- **SC-002**: A box with a badge and the same box without it resolve to identical size and position in 100% of a documented layout set (flow, stack, grid, none).
- **SC-003**: A connector to a badged anchor never has its published end inside the badge's rectangle, for every side the connector can approach from.
- **SC-004**: A fit box with any combination of the nine zones holds every text without overlap, for a documented set of combinations, with every size matching its hand derivation.
- **SC-005**: Every document that does not use the new forms resolves to byte-identical geometry and an identical image before and after this feature.
- **SC-006**: An agent given only the format skill writes a valid box with a multi-position text and a colored badge on its first attempt in the documented examples (zero validation errors).

## Assumptions

- Badges apply to `box` only in this version; containers, text elements and tables are later work.
- A box's `text` stays a plain string in the common case; the map form is only for several places at once.
- Per-text styling is part of this feature through the `{text, class, style}` zone value (owner decision), written exactly as a badge's; no styling is shared between zones other than what the box's own text style provides.
- A badge's own look is written with `class` and `style` in the `{text, class, style}` form (owner decision in clarify); no separate color shorthand is added.
- The default badge position is the top-right corner; straddling the outline is the only placement; an inside-the-box placement is possible later through a theme property and is not built.
- The gap between texts that share a row or column is the new style property `text.gap` (default `$space.2`, owner decision in clarify); no new unit is introduced.
- A connector that ends at a badge keeps its attachment's anchor name and spacing; only the drawn end moves (FR-016).
- Pre-1.0: the feature is additive, so no migration note is needed; the existing `text` string form is unchanged.
- CLI and MCP surfaces gain no new flags or tools; they pick the change up through the core (INV-C5).
- The numbered markers and table-cell badges planned in 001 stay unbuilt; this feature neither builds nor blocks them.
