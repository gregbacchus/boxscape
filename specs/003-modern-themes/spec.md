# Feature Specification: Modern Built-in Themes

**Feature Branch**: `003-modern-themes`

**Created**: 2026-12-17

**Status**: Draft

**Input**: User description: "Replace the built-in themes (light, dark, mono) with a modern, Miro-like family: a spacious pastel default with rounded corners (boxes, containers, connector elbows), no box outlines and subtle container outlines; a `compact` override; a `vivid` override; a dark pastel variant; composition through multiple `extends` entries. A connector corner-radius style property is required. A gradient fill value and `gradient` override theme are nice-to-have (P3)."

## Overview

Feature 001 shipped three built-in themes (`light`, `dark`, `mono`) that look like engineering drafts: hard outlines, square corners, tight spacing. Nobody depends on them yet. This feature replaces them with a family of built-in themes that looks like a modern whiteboard tool: roomy, soft and quiet, so that a diagram written by an agent looks presentable with no styling at all.

The family is built from small, composable pieces. One **default** theme defines the look. **Overrides** change one aspect only (spacing, palette) and are stacked with the existing multi-entry `extends` mechanism, so authors combine them instead of choosing from a grid of pre-made variants.

Two capabilities are missing from the format and are added here: a **connector corner radius** (elbow bends drawn as smooth curves) and, as a lower-priority extra, a **gradient fill**.

Out of scope: rendering to images (a later feature consumes the result), new element types, user-selectable palettes beyond the built-ins, and any CLI or MCP surface.

## Clarifications

### Session 2026-12-17

- Q: What curve shape should a rounded bend use? → A: Author-facing setting is just one radius; the curve is a quadratic Bézier from start trim point to end trim point with the original bend corner as control point (integer arithmetic only). No extra author-visible options.
- Q: What happens when an override theme is listed alone? → A: Valid. Unset properties fall back to the engine defaults, and the engine defaults are the same values as the default theme, so `[compact]` alone equals `[default, compact]`. No warning or error.
- Q: Do the engine defaults equal the default theme for every stack, custom themes included? → A: Yes, for every stack. No custom themes exist yet, so nothing is lost; existing fixtures that relied on the old bare values are re-derived.
- Q: Is there an opt-out from the default baseline (a `bare` built-in)? → A: No. Authors who want different values override the individual properties; geometry fixtures set every property they depend on explicitly.
- Q: Do unstyled boxes cycle through palette hues? → A: No. All unstyled boxes share one neutral pastel fill; hues are used only when an author names a palette token.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - A good-looking default with no styling (Priority: P1)

An author (usually an AI agent) writes a diagram that names no theme, or names the default theme. Boxes, containers and connectors take on a spacious, soft look: muted pastel fills, generous padding and gaps, rounded corners, no outline on boxes, a faint outline on containers.

**Why this priority**: Most diagrams are never styled. The default is the product's first impression.

**Independent Test**: Resolve a diagram with no styling and check the effective style of a box, a container and a connector against the documented default values.

**Acceptance Scenarios**:

1. **Given** a diagram that names no theme, **When** styles are resolved, **Then** the default theme applies.
2. **Given** the default theme, **When** the effective style of a box is read, **Then** it has a pastel fill, rounded corners, and no visible outline.
3. **Given** the default theme, **When** the effective style of a container is read, **Then** it has a larger corner radius than a box and a 1-unit low-contrast outline.
4. **Given** the default theme, **When** two boxes sit in a container, **Then** the container padding and the gap between boxes are larger than in the retired themes.
5. **Given** the default theme, **When** text color is compared with its box fill, **Then** the contrast ratio is at least 4.5:1.

---

### User Story 2 - Rounded connector elbows (Priority: P1)

An author asks for connector bends to be rounded by setting one style property, in a theme or on a single connector. Elbow and multi-segment routes then turn through smooth curves of that radius instead of sharp corners. The default theme turns this on.

**Why this priority**: Required by the owner; the whole modern look depends on it, and it cannot be achieved with the current property set.

**Independent Test**: Resolve a connector with a three-segment route at several radii and check the published corner points and curve against fixtures.

**Acceptance Scenarios**:

1. **Given** a connector with a bend and radius 0, **When** resolved, **Then** the route and its drawn outline are identical to today's output (sharp corners).
2. **Given** a bend with segments longer than twice the radius, **When** the radius is r, **Then** the curve starts and ends exactly r from the bend point along each adjacent segment.
3. **Given** a bend where an adjacent segment is shorter than the radius, **When** resolved, **Then** the radius used at that bend is reduced so neighboring bends never overlap, and the reduction rule is documented and fixture-tested.
4. **Given** a bend next to a line jump, **When** resolved, **Then** the rounding never moves into or over the jump.
5. **Given** a straight route, **When** a radius is set, **Then** nothing changes.
6. **Given** any radius, **When** the route is resolved, **Then** the exact polyline points (anchors, bends, jumps) are unchanged; rounding adds only derived data.

---

### User Story 3 - Compact variant and stackable overrides (Priority: P1)

An author wants denser diagrams. They add a `compact` override to the theme list. It reduces padding, gaps, margins, radii and font size and changes nothing else. Overrides stack in order: `extends: [boxscape/default@1, boxscape/compact@1]`.

**Why this priority**: Density is the most common need (large diagrams) and proves the composable-override design.

**Independent Test**: Resolve the same diagram with default and with default plus compact; compare every property that differs.

**Acceptance Scenarios**:

1. **Given** the default plus `compact`, **When** styles are resolved, **Then** only spacing, radius and font-size properties differ from the default.
2. **Given** `[compact, default]` (reversed), **When** resolved, **Then** the result equals `[default, compact]`: the default theme is always applied first, so naming it later does nothing, and the documentation says so.
3. **Given** the default plus `compact` plus `vivid`, **When** resolved, **Then** both overrides apply and neither undoes the other.
4. **Given** an override listed alone with no base, **When** resolved, **Then** the result equals the default theme plus that override.

---

### User Story 4 - Vivid and night palettes (Priority: P2)

An author wants stronger color or a dark background. `vivid` replaces the pastel palette with saturated fills and white text, leaving geometry alone. `night` provides deep tinted fills on a slate background with light text.

**Why this priority**: Useful and cheap once the default exists, but the default is useful without them.

**Independent Test**: Resolve one diagram under each palette and compare against the documented token tables; check text/fill contrast.

**Acceptance Scenarios**:

1. **Given** the default plus `vivid`, **When** styles are resolved, **Then** only color properties differ from the default.
2. **Given** the `night` theme, **When** text color is compared with each fill, **Then** the contrast ratio is at least 4.5:1.
3. **Given** `vivid` listed with `night`, **When** resolved, **Then** the result is valid and every text/fill pair still meets 4.5:1 or the documentation says which combination does not.

---

### User Story 7 - Agents discover the palette and tokens (Priority: P1)

An agent about to write a diagram asks which tokens the active theme stack defines, and gets every token with its name, kind (color, length, font, etc.), resolved value and a short purpose. It then refers to named palette and fill tokens (for example a set of pastel fills) instead of inventing hex values, so its diagrams stay on-theme and change correctly when an override swaps the palette.

**Why this priority**: The audience is AI agents. A palette they cannot enumerate is a palette they will not use.

**Independent Test**: Query the tokens of `[default]`, then `[default, vivid]`; compare against the documented tables and check that values changed only where the override says.

**Acceptance Scenarios**:

1. **Given** a theme stack, **When** its tokens are queried, **Then** every token is returned with name, kind, resolved value, purpose, and the built-in that last set it, in a deterministic order.
2. **Given** the default theme, **When** the palette tokens are queried, **Then** a named set of fill tokens (several distinct pastel hues) and matching text and line tokens are present.
3. **Given** an element whose fill is a palette token, **When** `vivid` is stacked, **Then** the element's resolved fill changes with no edit to the diagram.
4. **Given** a diagram that uses an unknown token, **When** loaded, **Then** the existing unknown-token diagnostic lists the valid token names as its hint.

---

### User Story 5 - Old built-ins retired cleanly (Priority: P1)

The `light`, `dark` and `mono` built-ins no longer exist. Every example, fixture, test, schema, guide and generated reference that used them now uses the new family. Naming a retired theme gives a clear diagnostic that names the replacement.

**Why this priority**: The repository must stay consistent and green; stale references would break documentation and examples.

**Independent Test**: Search the repository for the retired names; run the full gate, the example tests and the website build.

**Acceptance Scenarios**:

1. **Given** a diagram that references a retired theme, **When** loaded, **Then** it fails with a stable error code whose hint names the replacement.
2. **Given** the repository, **When** it is searched for the retired names, **Then** the only matches are the retirement diagnostic, its documentation, and the changelog or migration note.
3. **Given** the published JSON Schema, **When** regenerated, **Then** it matches the committed copy.

---

### User Story 6 - Gradient fills (Priority: P3, nice to have, deferred to feature 004)

An author gives a fill as a two-color linear gradient with an angle, in a theme or on an element. A `gradient` override theme turns every pastel fill into a gradient from that color to a slightly deeper tint.

**Why this priority**: Decoration only; can ship later without affecting the rest. If planning shows it is large, it is split into its own feature.

**Independent Test**: Resolve fills with gradient values and check parsed stops, angle and the diagnostics for invalid forms.

**Acceptance Scenarios**:

1. **Given** a fill written as a gradient, **When** loaded, **Then** it round-trips unchanged through canonical form.
2. **Given** a gradient with fewer than two stops or an invalid angle, **When** loaded, **Then** every problem is reported at once with locations and hints.
3. **Given** the default plus `gradient`, **When** styles are resolved, **Then** only fill properties differ from the default.
4. **Given** text over a gradient, **When** contrast is checked, **Then** the worst stop is used.

---

### Edge Cases

- Radius larger than the shortest adjacent segment: clamped per User Story 2.
- Radius on a self-loop, on a route with waypoints or pins, and on a curve-shaped route: each defined in the contract (a curve route is unaffected).
- Negative, non-numeric or out-of-range radius: rejected with the existing range and type diagnostics.
- Zero-length segments produced by coincident bends: no division by zero, no NaN, output stays integer fixed point.
- A theme list that names the same override twice: allowed, idempotent.
- A theme list that names a retired theme alongside a new one: the retirement error is reported together with all other problems.
- A box with `stroke: none` has no outline. Resolved geometry never depends on stroke or stroke width (it reads neither), and the contract says so, so removing outlines cannot move anything.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The format MUST provide exactly these built-in themes: `default`, `compact`, `vivid`, `night` (the dark pastel theme; named `night` so the retired `dark@1` is never reused with different content), each versioned like existing built-ins (`boxscape/<name>@1`); `gradient` is added only if User Story 6 ships. The existing `light`, `dark` and `mono` built-ins MUST be removed. `compact`, `vivid` and `night` are overrides that change tokens only (see research R2).
- **FR-002**: A diagram that names no theme MUST use the default theme.
- **FR-003**: The default theme MUST give boxes a muted pastel fill, rounded corners and no outline; give containers rounded corners larger than boxes and a 1-unit low-contrast outline; and give connectors rounded elbows.
- **FR-004**: The default theme MUST use larger spacing than the retired themes: container padding, sibling gap and margins each at least 1.5 times the retired values.
- **FR-005**: `compact` MUST override only tokens that set spacing, radii, stroke weights, type sizes and marker and jump sizes (token namespaces `space`, `radius`, `stroke`, `font` except the font family, `marker`, `jump`). `vivid` MUST override only color tokens. `night` MUST provide a dark background with light text. No override may redefine a property outside its stated aspect (checked by a test). Overrides contain tokens only: no rules and no slot layouts.
- **FR-005a**: Themes MUST define named palette tokens: a set of distinct fill hues (at least six) each with a paired readable text color, plus neutral, line and container tokens, so authors reference named colors rather than literal values. The set is the same names in every palette-bearing built-in; overrides change values, not names.
- **FR-005b**: The tokens of any theme stack MUST be queryable from the core library as a deterministic, versioned listing: name, kind, resolved value, purpose and defining theme. The listing is also published in the generated reference. (CLI and MCP exposure follows in a later frontend feature; the listing is shaped so they can serve it unchanged.)
- **FR-006**: Built-in overrides MUST compose through the existing ordered `extends` list; later entries win over earlier ones, and the default theme is always the implicit first layer; no new composition mechanism is added.
- **FR-007**: Every text/fill and text/container pairing produced by a built-in theme or documented combination MUST have a contrast ratio of at least 4.5:1, verified by a test.
- **FR-008**: A new connector corner-radius style property MUST exist. It is a length; 0 (the default when unset) means sharp corners and preserves all current output byte for byte. It MAY be set in a theme, rule, container-scoped rule or on a single connector.
- **FR-009**: With a radius r, each bend MUST be drawn as a smooth curve that starts and ends at the same distance from the bend point along its two segments. That distance is r, clamped to half the length of each adjacent segment (and to the free distance before any line jump), so adjacent rounded bends never overlap and rounding never touches a jump.
- **FR-010**: Rounding MUST NOT change the resolved route polyline (anchors, bends, waypoints, jumps). It adds derived per-bend data (the two trim points and the control point, which is the original bend corner; the curve is a quadratic Bézier between the trim points) to the resolved geometry, computed in exact fixed-point arithmetic with the documented rounding rules, so that two implementations agree to the last digit (002 INV-G1 style guarantee).
- **FR-011**: Arrow marker direction and clearance MUST be computed from the final straight segment as today; rounding MUST NOT rotate or move an end marker.
- **FR-012**: A connector `route.curve` style (if present in the format) MUST be unaffected by the corner radius, and the contract MUST say so.
- **FR-013**: Referencing a retired built-in MUST produce a stable error code, with a hint naming the replacement, reported alongside all other diagnostics.
- **FR-014**: All examples, fixtures, tests, snapshots, schemas, README, AGENTS.md, skills, specs that describe current behavior, and website pages MUST be updated to the new family in the same change. The generated theme reference MUST list every token and rule of every built-in with an executed example (Constitution Principle VIII; INV-Q4, INV-Q5).
- **FR-015**: Built-in theme files MUST stay pinned: a test fails when their content changes without a version bump (existing behavior, extended to the new files).
- **FR-016** (P3, deferred to feature 004; not part of this feature's definition of done): If delivered, the fill property MUST accept a linear gradient of two or more color stops and an angle, expressed in the canonical syntax and round-tripping losslessly; invalid forms are reported with locations and hints; contrast uses the worst stop.
- **FR-017** (P3, deferred to feature 004): If delivered, a `gradient` override theme MUST change fill properties only.

### Key Entities

- **Token listing**: The enumerable set of tokens of a theme stack with kind, value, purpose and origin.
- **Built-in theme**: A named, versioned, pinned theme document shipped with the tool.
- **Override theme**: A built-in intended to be listed after a base; changes one aspect only (spacing, palette, fill style).
- **Connector corner radius**: A length style property on connectors controlling bend rounding.
- **Rounded bend**: Derived geometry for one bend: where the curve starts, where it ends, and its control point.
- **Retired theme**: A removed built-in name that now yields a migration diagnostic.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A diagram with no theme or styling resolves to the pastel, rounded, outline-free default; every property in FR-003 is checked by an executed example.
- **SC-002**: Resolving the same diagram with `[default, compact]` yields a bounding area at most 70% of the default's for a diagram of three nested containers with at least ten boxes.
- **SC-003**: With radius 0 or unset, route geometry for a given set of resolved style values is identical to features 001 and 002. Fixtures whose numbers change only because the baseline spacing, padding or fonts now come from the default theme are re-derived and re-verified, and each such change is listed in the migration note.
- **SC-004**: For every bend in the fixture set, the rounded-bend data reproduces byte for byte in two independent implementations (the resolver and the test oracle).
- **SC-005**: A text search of the repository for the retired theme names finds only the retirement diagnostic, its documentation, and the migration note.
- **SC-006**: The built-in theme reference documents 100% of tokens, rules and containers of each built-in, and a coverage test fails if any is missing.
- **SC-002a** (provisional): the 70% threshold in SC-002 is confirmed or adjusted from measurement during implementation (tasks T030).
- **SC-006a**: An agent can obtain the complete palette of any theme stack from one query and every palette token has a documented purpose.
- **SC-007**: All built-in text/fill pairs meet a 4.5:1 contrast ratio.
- **SC-008**: Full quality gates, generated-artifact drift checks and the website build pass.

## Assumptions

- The retired themes have no users, so no deprecation period or compatibility shim is needed; only a clear error.
- Rendering is a later feature. This feature defines styles and derived geometry; it does not draw pixels. Mock-ups of the intended look exist only as a design aid.
- Property and diagnostic names (for example `corner.radius`), token names, exact palette values and pixel values are decided in planning; the spec fixes the behavior and the relative values above.
- New built-ins start at version 1; names are `boxscape/default@1`, `boxscape/compact@1`, `boxscape/vivid@1`, `boxscape/night@1`.
- This feature is stacked on `002-geometry-resolution` (PR #2 unmerged) because it extends resolved route geometry and updates 002 fixtures that reference the retired themes. It rebases onto `main` after PR #2 merges.
- Gradient fills (FR-016, FR-017, User Story 6) are deferred to feature 004 and are not implemented here; the design sketch is in research R8.

## Example regression coverage

- **SC-009** (INV-D1, INV-Q4, INV-S3) Reviewers can inspect an image of each valid diagram, including geometry fixtures. Adding, deleting or visually changing a diagram requires reviewing its snapshot. Invalid diagnostic inputs and standalone theme definitions are outside the diagram set.

> **Amended by [005-element-anchors](../005-element-anchors/spec.md).** The unstyled box fill is blue, not neutral gray, and the built-in themes are version 1 only.
