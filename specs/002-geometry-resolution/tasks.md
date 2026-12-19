---

description: "Task list for 002-geometry-resolution"
---

# Tasks: Geometry Resolution

**Input**: Design documents from `/specs/002-geometry-resolution/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Scope**: A pure, integer-only resolver in `boxscape-core::geom`: text measurement, container layout, anchors and even spacing of connector ends, default and steered routes, jumps, label boxes, marker outlines, conformance fixtures, independent oracle, generated schema and exhaustive documentation. Out of scope: rendering, CLI/MCP, other element families (003 to 005), `ellipse@deg`.

**Tests**: Included and written **first** (Constitution Principle IV, NON-NEGOTIABLE): each test task must be seen failing for the right reason before its implementation task begins. Fixture expected values are derived by hand from `contracts/` and recorded in each fixture's header comment; they are never generated from the code under test.

**Organization**: Tasks are grouped by user story. The user stories are all P1 or P2; phases below follow dependency order: text measurement (US2) feeds layout (US1), and markers (US6) feed jump suppression (US5), so those come first.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: US1 layout, US2 text, US3 anchors and spacing, US4 routes, US5 jumps, US6 markers, US7 conformance
- All paths are relative to the repository root.
- Constrained fields are cited as `data-model.md Entity.field`; the data model is the canonical definition.
- Pushing the branch (needed for the CI confirmation tasks) requires the user's explicit permission (AGENTS.md); do not push without it.
- Commit after each completed task or coherent group once the quality gates pass (AGENTS.md); put the task IDs in the commit message.

---

## Phase 1: Setup (Shared Infrastructure)

- [X] T001 Create the module tree `crates/boxscape-core/src/geom/{mod,num,text,layout,anchors,spacing,route,jumps,labels,markers,result}.rs` and `geom/metrics/mod.rs` as empty documented modules, export `pub mod geom;` from `crates/boxscape-core/src/lib.rs`; the crate must still build with `#![warn(missing_docs)]` and the workspace lints
- [X] T002 [P] Create fixture directories `examples/geometry/` (with a `README.md` stating the hand-derivation rule and header-comment convention) and `crates/boxscape-core/tests/support/oracle.rs` as an empty module declared in `tests/support/mod.rs`
- [X] T003 [P] Add `cargo xtask metrics` as a stub subcommand in `crates/xtask/src/main.rs` that prints a not-implemented error and exits non-zero (replaced in T020)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: numerics, result types, diagnostics, entry point, and the 001 amendments that every story needs.

- [X] T004 [P] Write failing tests for numerics in `crates/boxscape-core/tests/geom_num.rs`: checked add/sub/mul with `i128` intermediates; range limit (absolute value above 10⁹ thousandths → `resolve.overflow` with element and property); rounding half away from zero for P-pct, P-div, P-mid, P-frac; `isqrt`; `round_sqrt(n, d)` including halves; `INV_SQRT2` equals 707107 via `round_sqrt(10¹², 2)`; the named constants and `ROUNDING_POINTS` table exist (contracts/numerics-and-text.md N1 to N4)
- [X] T005 Implement `crates/boxscape-core/src/geom/num.rs` (`Len` newtype over the existing `Num`, checked ops, rounding helpers named after the rounding-point IDs, `isqrt`, `round_sqrt`, and the named constants and `ROUNDING_POINTS` table of N4, all `pub` so `xtask docs` can read them) until T004 passes; no `f64`, no `unwrap`/`expect`
- [X] T006 [P] Write failing tests that `resolve.overflow`, `route.marker_clearance`, and `text.font_substituted` exist in the catalog with severity, exit code, description, hint, and that `route.entry_direction` does not exist, in `crates/boxscape-core/tests/geom_diagnostics.rs` (contracts/diagnostics.md)
- [X] T007 Add the three codes to `crates/boxscape-core/src/diag.rs` (`code::RESOLVE_OVERFLOW`, `ROUTE_MARKER_CLEARANCE`, `TEXT_FONT_SUBSTITUTED`, `ALL`, `DESCRIPTIONS`, default severity, exit code) until T006 passes
- [X] T008 [P] Add executed examples for the new codes: `examples/errors/resolve.overflow.invalid.yaml` (with `.setup.json` if needed), `route.marker_clearance.invalid.yaml`, `text.font_substituted.invalid.yaml`, and update `crates/boxscape-core/tests/error_catalog.rs` expectations so the catalog test covers them (INV-Q4). **Done in part:** the three codes are listed in `NOT_YET` and described as reserved (their stages do not exist yet); the stage task that first raises each code (resolve.overflow in the layout phase, `text.font_substituted` in T022, `route.marker_clearance` in the routes phase) must add its executed example, remove the code from `NOT_YET` and drop the "Reserved for geometry resolution" prefix in `diag.rs`, then run `cargo xtask docs`
- [X] T009 Extend the executed-example runner so resolution-phase codes can have examples: write a failing test in `crates/boxscape-core/tests/error_catalog.rs` for an example whose triggering document passes validation but fails `geom::resolve` (for example a `layout.cycle` through percent-of-fit), then extend `crates/boxscape-core/src/error_example.rs` (`run` calls `geom::resolve` when validation passes and the setup file sets `"resolve": true`) and `crates/xtask/src/docs.rs` to render the diagnostics it returns (INV-Q4)
- [X] T010 [P] Write failing serialization tests for the result types in `crates/boxscape-core/tests/geom_result.rs`: ordered maps by id, field order as in data-model.md, `schema_version: "1"`, all-or-nothing (`Resolution.diagnostics` carries errors and `geometry` is absent on failure), `Attachment.fraction` and `Attachment.spaced`, `Hop.merged`, `MarkerOutline.base` (data-model.md Resolution, ResolvedGeometry, ElementGeometry, ConnectorGeometry, Attachment, Hop, MarkerOutline)
- [X] T011 Implement `crates/boxscape-core/src/geom/result.rs` with `Resolution`, `ResolvedGeometry`, `ElementGeometry`, `TextBox`, `ConnectorGeometry`, `Attachment`, `Segment`, `Curve`, `Hop`, `LabelBox`, `MarkerOutline`, `Rect`, `Point` deriving `serde` and `schemars`, until T010 passes
- [X] T012 Extend `crates/xtask/src/main.rs` and `crates/boxscape-core/src/schema.rs` to generate `schemas/geometry.schema.json` from `ResolvedGeometry`/`Resolution`; extend `crates/boxscape-core/tests/schema_drift.rs` to cover it; run `cargo xtask schemas` (INV-C1, INV-C3)
- [X] T013 Write failing tests for the entry point in `crates/boxscape-core/tests/geom_resolve.rs`: `geom::resolve(&loaded, &limits)` on an empty diagram returns an empty `ResolvedGeometry`; a document that failed validation returns its diagnostics and no geometry; the work budget `limit.work` is spent and exceeded deterministically (contracts/resolved-geometry.md)
- [X] T014 Implement `crates/boxscape-core/src/geom/mod.rs` (`resolve`, resolution order stages as stubs, work-budget helper reusing `Limits.work`, collection of all errors in one pass with locations from `Loaded.spans`, result assembly) until T013 passes
- [X] T015 [P] Amend the merged 001 artifacts, recorded in the same commit: `specs/001-diagram-file-format/contracts/anchors.md` (bare side names are spaced, `ellipse@deg` note no longer references `libm`, link to 002 anchors contract), `specs/001-diagram-file-format/contracts/algorithms.md` (A1, A2, A4, A7 marked superseded like A3), `specs/001-diagram-file-format/research.md` R3 (superseded by 002 R1)
- [X] T016 Write a failing test in `crates/boxscape-core/tests/connectors.rs` that a `segments` index up to 4 per leg is accepted (5 segments per leg) and 5 is rejected with the updated `route.bad_segment` message, then change `SEGMENTS_PER_LEG` to 5 in `crates/boxscape-core/src/validate/connectors.rs` and update the `route.bad_segment` example and message text (contracts/diagnostics.md)

**Checkpoint**: numerics, result types, diagnostics, and `resolve()` skeleton exist; 001 contracts amended.

---

## Phase 3: User Story 2 - Measure text identically everywhere (Priority: P1)

**Goal**: Exact text boxes from committed metrics tables.

**Independent Test**: Measure the fixture strings and compare to the published expected widths, heights, and line breaks.

- [X] T017 [US2] Verify and record the unverified facts in `specs/002-geometry-resolution/research.md` R3: the Inter version and license file, the chosen monospace family (JetBrains Mono is the candidate) and its license, a pinned download URL and SHA-256 for each font file, and the font-reading crate for `xtask` (candidate `ttf-parser`: license, maintenance, `cargo deny check`); do not proceed to the generator task until recorded
- [X] T018 [P] [US2] Write failing text tests in `crates/boxscape-core/tests/geom_text.rs`: font selection (`serif` and unknown names map to `sans`, `Inter`/`sans-serif` exact, `monospace`/`mono` map to `mono`, weight 600 selects bold) with `text.font_substituted`; width as `round(Σ advance × size / 1000)` with one rounding; fallback advances (CJK 1000, combining 0, unlisted 600, control 0); wrapping (explicit newlines, space and hyphen breaks, over-long word overflow with `layout.text_overflow`, no wrapping without a definite width, spaces dropped at breaks); line height `round(size × line.height / 1000)` with default 1250; box width and height (contracts/numerics-and-text.md T1 to T3)
- [X] T019 (fixture: text-measure; the long/emoji/RTL cases are in tests/geom_text.rs) [P] [US2] Hand-derive and write text fixtures `examples/geometry/text-measure.boxscape.yaml` (+ `.geometry.json`) covering short, long, multi-line, mixed scripts, emoji, right-to-left, fixed width wrap, over-long word; record the arithmetic in the header comment. **Deferred:** a full-geometry fixture needs layout (Phase 4); write it with T034 once `resolve` produces element boxes. The text unit tests in `geom_text.rs` already carry hand-derived expectations
- [X] T020 [US2] Implement the generator in `crates/xtask/src/main.rs` (`cargo xtask metrics`): read font files from a local directory given by `--fonts <dir>` (verifying each file's SHA-256 against the recorded value; no network access in the generator), extract advances in thousandths of an em for the code points in scope (Basic Latin, Latin-1, Latin Extended-A, common punctuation), write `crates/boxscape-core/src/geom/metrics/{sans_regular,sans_bold,mono_regular,mono_bold}.rs` with a header recording font name, version, license, checksum; replaces the stub from T003
- [X] T021 [US2] Fetch the pinned fonts by hand into a scratch directory (not committed), run `cargo xtask metrics --fonts <dir>`, commit the generated tables, add the OFL notices to a `NOTICE` section in `README.md` and the `crates/boxscape-core/src/geom/metrics/mod.rs` docs, and add `crates/boxscape-core/tests/metrics_headers.rs` verifying that every committed table's header records font name, version, license and SHA-256 and that table shape and fallback entries match the contract (CI cannot download fonts, so it does not regenerate)
- [X] T022 [US2] Implement `crates/boxscape-core/src/geom/text.rs` (font selection, advances with fallbacks, wrapping, line boxes, `TextBox`) until T018 and T019 pass
- [X] T023 [US2] Add the `max-width` property that spec G-011a relies on but 001 does not have (checked: no `max-width` in `crates/boxscape-core/src`): test first in `crates/boxscape-core/tests/reader.rs` and `value_static.rs` (positive length only, accepted on `text` and box-like elements, canonical key order), then add it to the model (`crates/boxscape-core/src/model/element.rs`, `from_node.rs`, `canon.rs`, canonical order), regenerate `schemas/diagram.schema.json` with `cargo xtask schemas`, and document it in the properties reference and an example under `examples/shapes/`; wire it into `geom/text.rs` as a definite width (spec G-011a)

**Checkpoint**: text boxes are exact and fixture-verified.

---

## Phase 4: User Story 1 - Resolve container layout to exact geometry (Priority: P1) 🎯 MVP

**Goal**: Exact element boxes, content boxes, slots, overflow and cycle reporting.

**Independent Test**: A container with a title slot and three children in a horizontal stack with gap and center alignment resolves to the documented numbers; switching to column changes positions only.

- [X] T024 [P] [US1] Write failing size tests in `crates/boxscape-core/tests/geom_layout_sizes.rs`: fixed, fit (children, padding, reserved slots, explicit children), `auto` as `fit`, percent of parent content, `min-size`/`max-size` clamp last, fill sharing with floor shares and the remainder to the first fill children, redistribution when a fill child violates min or max (at most one round per fill child), negative available space (contracts/layout.md L2, L3)
- [X] T025 [P] [US1] Write failing mode tests in `crates/boxscape-core/tests/geom_layout_modes.rs`: stack row and column with gap, margins, align (start, center, end, stretch only for fill or unset), justify (start, center, end, space-between with leftover thousandths to the first gaps, single child), flow wrapping (strictly greater) and `stack` with `wrap: true` equal to `flow`, grid (columns, row-major, column width and row height), none (contracts/layout.md L5)
- [X] T026 [P] [US1] Write failing tests in `crates/boxscape-core/tests/geom_layout_explicit.rs`: explicit children by fixed, percent and relative value forms, removed from flow, fit container grows to include them, fixed container keeps size with `layout.overflow`, `clip` suppresses the warning, slots reserve space by the theme's `placement` and `size` (`top`, `bottom`, `left`, `right`, the corner forms, several slots on one edge stacked in slot order; `lane` header `left` with `size: 40` from the built-in themes) and empty slots reserve none, `border` placement reserves none (contracts/layout.md L6, L7)
- [X] T027 [P] [US1] Write failing tests in `crates/boxscape-core/tests/geom_layout_cycles.rs`: percent of a fit parent, self-referencing relative values, mutual references → `layout.cycle` listing every element; all errors found in one pass; no geometry returned; `resolve.overflow` for coordinates beyond range (contracts/layout.md L1, spec G-025); also failing tests for the canvas rule (`auto` bounds including connector paths, labels and markers plus margin, fixed size, empty diagram) in `crates/boxscape-core/tests/geom_canvas.rs` (contracts/layout.md L9, spec G-027)
- [X] T028 (fixtures: stack-row, stack-column, fill-remainder, grid, edge-empty-fit; the rest in tests/geom_layout_*.rs) [P] [US1] Hand-derive and write fixtures `examples/geometry/stack-row.boxscape.yaml`, `stack-column.boxscape.yaml`, `fill-remainder.boxscape.yaml`, `fill-minmax.boxscape.yaml`, `flow-wrap.boxscape.yaml`, `grid.boxscape.yaml`, `explicit-children.boxscape.yaml`, `slots-all-kinds.boxscape.yaml` (`group`, `card`, `panel`, `lane`), `overflow-clip.boxscape.yaml`, `canvas-auto.boxscape.yaml` (margin default and `space.canvas`), `canvas-fixed.boxscape.yaml` with `.geometry.json` expected files and derivation comments. **Deferred to T058/T059:** the fixtures are written together with the conformance harness that compares them; until then the hand-derived unit tests in `geom_layout_*.rs`, `geom_canvas.rs` and `geom_layout_text.rs` carry the expectations. The defaults the tests needed are recorded in `contracts/layout.md` L10
- [X] T029 [P] [US1] Add executed examples `examples/errors/layout.cycle.invalid.yaml` updates (resolution cycle) and `layout.overflow.invalid.yaml` so both codes are exercised by `error_catalog.rs` through the resolver as well as the validator
- [X] T030 [US1] Implement the bottom-up size pass in `crates/boxscape-core/src/geom/layout.rs` (fixed, fit, percent, fill with remainder and redistribution, min/max) until T024 passes
- [X] T031 [US1] Implement the top-down position pass (stack, flow, grid, justify, align, none, order by (`order`, id), margins, padding, theme-driven slot reservation, explicit children, overflow, clip, cycle detection with element lists) in `crates/boxscape-core/src/geom/layout.rs` until T025 to T027 pass
- [X] T032 [US1] Wire text boxes (US2) into sizing: text and label elements use measured sizes, `fit` containers include them; fill `data-model.md ElementGeometry.box`, `.abs`, `.content`, `.slots`, `.clipped` and `ElementGeometry.text` in `crates/boxscape-core/src/geom/mod.rs`; all T028 fixtures pass
- [X] T033 [US1] Implement the canvas rule in `crates/boxscape-core/src/geom/mod.rs` after connectors, labels and markers are resolved (re-run as the last resolution stage; fixed size path first), until `geom_canvas.rs` passes; fill `data-model.md ResolvedGeometry.canvas`; the connector, label and marker contributions are enabled by the later stories' tasks (leave their cases ignored with a pointer until then)
- [X] T034 [US1] Write a property test in `crates/boxscape-core/tests/geom_properties.rs` using `tests/support/generate.rs`: auto-laid-out siblings never overlap and no coordinate overflows (INV-M5), resolution never panics on generated documents (INV-S2), resolving twice is byte-identical (INV-D1)

**Checkpoint**: US1 and US2 deliver the MVP: exact boxes for any document without connectors.

---

## Phase 5: User Story 3 - Attach connectors at exact anchor points (Priority: P1)

**Goal**: Exact anchors, `side@f`, and even spacing of connector ends.

**Independent Test**: Eight connectors on one side get eight distinct points; every named anchor of every shape matches the published table.

- [X] T035 [P] [US3] Write failing anchor tests in `crates/boxscape-core/tests/geom_anchors.rs`: every published anchor of rectangle, rounded (arc midpoints), ellipse (`ne se sw nw` via `INV_SQRT2`), diamond (vertices and edge midpoints), cylinder (`top-center`, `bottom-center`, cap `ry`), container slots (contracts/anchors-and-spacing.md A1, A6)
- [X] T036 [P] [US3] Write failing `side@f` tests in `crates/boxscape-core/tests/geom_side_fraction.rs` for every shape and side at f = 0, 0.3, 0.5, 1, including rounded clamping, ellipse via `round_sqrt`, diamond edges, cylinder caps and straight sides (contracts/anchors-and-spacing.md A2)
- [X] T037 [P] [US3] Write failing spacing tests in `crates/boxscape-core/tests/geom_spacing.rs`: one end lands at the midpoint; n ends at `i/(n+1)`; explicit `@f` ends never move; equal explicit fractions share a point; unpositioned ends apportioned to intervals by largest remainder, ties to the lower interval, with `P-spacing` rounding; order by the other end's box center projected on the side axis then connector id then start before end; result independent of declaration order; self-loop ends ordered start then end; default side by dominant axis with right, bottom, left, top ties; `anchor.coincident` for explicit proximity (contracts/anchors-and-spacing.md A3 to A5)
- [X] T038 (covered by tests/geom_anchors.rs, geom_spacing.rs, geom_side_fraction.rs and the oracle; fixtures: connector-straight, jump-crossing) [P] [US3] Hand-derive and write fixtures `examples/geometry/anchors-all-shapes.boxscape.yaml`, `side-fraction.boxscape.yaml`, `spacing-eight.boxscape.yaml` (eight ends on one side, plus two sharing `right@0.5`), `spacing-mixed.boxscape.yaml` (explicit and unpositioned ends on one side), `spacing-reorder.boxscape.yaml` with expected files and derivations
- [X] T039 [US3] Implement `crates/boxscape-core/src/geom/anchors.rs` (anchor table per shape published as data for the docs generator, `side@f` per shape) until T035 and T036 pass; fill `data-model.md ElementGeometry.anchors`
- [X] T040 [US3] Implement `crates/boxscape-core/src/geom/spacing.rs` (collect ends per target box (element or slot) and side, intervals, apportionment, positions, ordering, resolved `Attachment.fraction` and `.spaced` per `data-model.md Attachment.fraction`) until T037 and T038 pass
- [X] T041 (declaration_order_changes_nothing in tests/geom_oracle.rs) [US3] Add a property test to `crates/boxscape-core/tests/geom_properties.rs`: reordering elements and connectors in a document changes no resolved coordinate (SC-007); up to eight unpositioned ends on a side occupy distinct points

---

## Phase 6: User Story 4 - Resolve default and steered elbow routes (Priority: P1)

**Goal**: Exact default routes with no segment limit, waypoints, segment pins, self-loops, straight and curve.

**Independent Test**: Each direction combination resolves to the published path; adding a waypoint and a pinned segment matches the documented combination.

- [X] T042 [US4] Add the `route.stub` style property that the route contract uses but 001 lacks (checked: not in `crates/boxscape-core/src/theme/style.rs`): failing tests first in `crates/boxscape-core/tests/theme_values.rs` (positive length, token reference accepted, unknown value rejected), then add `("route.stub", Kind::PositiveLength)` to the property table in `style.rs`, regenerate `schemas/diagram.schema.json` and `schemas/theme.schema.json` with `cargo xtask schemas`, and document it in the properties reference and an example under `examples/styling/`; `geom/route.rs` reads it with default `ROUTE_STUB_DEFAULT`
- [X] T043 [P] [US4] Write failing default-route tests in `crates/boxscape-core/tests/geom_route_default.rs`: straight when aligned within 500; Z with midpoint `m`; U with `X` plus stub for all four directions; L when the corner is ahead of both anchors; the 4-segment perpendicular fallback via `K`; the 5-segment opposite-behind route with lane `L` (and `S.perp + stub` when equal); zero-length removal and collinear merge; independence from other elements (contracts/routes-and-jumps.md R1, R2)
- [X] T044 [P] [US4] Write failing tests in `crates/boxscape-core/tests/geom_route_steered.rs`: waypoints (first leg perpendicular rule, exact pass-through), `segments` pins by fixed, percent, relative and end-relative values following moved elements, `route.crosses_element` warning without rerouting, `route.overlap` warning, connectors between containers resolved in the owning container's space (contracts/routes-and-jumps.md R4)
- [X] T045 [P] [US4] Write failing tests in `crates/boxscape-core/tests/geom_route_other.rs`: `straight` is one segment; `curve` stores exact control points with `d = round((|dx| + |dy|) / 4)` and evaluates a point at `t` with one final division; self-loop on the right side by default from spaced slots, with named sides, and with ends on the same point (contracts/routes-and-jumps.md R5, R2 rule 6); in the same file a canvas test case that includes a curve's control points
- [X] T046 (hand-derived unit tests in tests/geom_route_*.rs / geom_jumps.rs; fixtures: connector-elbow, jump-crossing) [P] [US4] Hand-derive and write fixtures `examples/geometry/route-facing.boxscape.yaml`, `route-same-direction.boxscape.yaml`, `route-perpendicular.boxscape.yaml`, `route-perpendicular-fallback.boxscape.yaml`, `route-behind.boxscape.yaml`, `route-waypoints.boxscape.yaml`, `route-pinned-percent.boxscape.yaml`, `route-self-loop.boxscape.yaml`, `route-curve.boxscape.yaml` with expected files and derivations
- [X] T047 [US4] Visually check the 4- and 5-segment shapes and the curve control distance on three sizes by rendering the fixtures once (Playwright/Chromium screenshot to the scratchpad, not committed); record the verdict in `specs/002-geometry-resolution/research.md` R8 and adjust the contract and fixtures first if a shape is wrong
- [X] T048 [US4] Implement `crates/boxscape-core/src/geom/route.rs` (directions, rules 1 to 7, stub points, waypoints, segments, straight, curve, self-loop, owning-container space, warnings) until T043 to T046 pass; fill `data-model.md ConnectorGeometry.owner`, `.path`, `.start`, `.end`; cite `Attachment.side` and `.point` and wire the results of spacing (T040) in
- [X] T049 [P] [US4] Write failing tests in `crates/boxscape-core/tests/geom_labels.rs` for label boxes: position `start`, `middle`, `end`, fraction along path length, offset, align (`start`, `center`, `end`), curve labels at parameter `t = f` (contracts/routes-and-jumps.md L1)
- [X] T050 (implemented; fixture: connector-label) [US4] Implement `crates/boxscape-core/src/geom/labels.rs` until T049 passes; fill `data-model.md ConnectorGeometry.labels` and `LabelBox`; add a label fixture `examples/geometry/labels.boxscape.yaml` with its expected file and derivation

---

## Phase 7: User Story 6 - Draw end markers with exact outlines (Priority: P2)

**Goal**: Exact marker outlines, orientation, base points.

**Independent Test**: Each marker at several sizes and four directions matches the published geometry.

- [X] T051 [P] [US6] Write failing marker tests in `crates/boxscape-core/tests/geom_markers.rs`: all 13 catalog markers at `s` of 4000, 8000, 12000 and in the four arrival directions (exact rotation, P-scale rounding), base points, curve end direction, `route.marker_clearance` when the final segment is shorter than the marker, path never shortened (contracts/markers.md M1 to M3)
- [X] T052 (tests/geom_markers.rs covers all markers; fixture: connector-arrow) [P] [US6] Hand-derive and write fixture `examples/geometry/markers-all.boxscape.yaml` (every marker, four directions) with its expected file and derivation
- [X] T053 [US6] Implement `crates/boxscape-core/src/geom/markers.rs` (marker table as data, scaling, rotation, base) until T051 and T052 pass; fill `data-model.md ConnectorGeometry.markers`, `MarkerOutline.parts` and `.base`; hook into `geom/mod.rs`

---

## Phase 8: User Story 5 - Show crossings with line jumps (Priority: P2)

**Goal**: Deterministic hops with overrides, merging, and suppression.

**Independent Test**: Two crossing connectors: the horizontal one hops; swapping declaration order changes nothing.

- [X] T054 [P] [US5] Write failing jump tests in `crates/boxscape-core/tests/geom_jumps.rs`: default horizontal hops over vertical; `none`, `over`, `under` overrides; both-want conflict hopped by the lexicographically smaller id; T-junction, shared endpoint, collinear overlap produce no hop (`route.overlap`); curves and diagonals never take part; hop span `x ± s/2`; merging of overlapping or touching hops; omission within `s` of a bend, an end marker base, or a label box; shapes `arc`, `gap`, `square`; declaration-order independence (contracts/routes-and-jumps.md J1)
- [X] T055 (hand-derived unit tests in tests/geom_route_*.rs / geom_jumps.rs; fixtures: connector-elbow, jump-crossing) [P] [US5] Hand-derive and write fixtures `examples/geometry/jumps-basic.boxscape.yaml`, `jumps-overrides.boxscape.yaml`, `jumps-merged.boxscape.yaml`, `jumps-suppressed.boxscape.yaml` with expected files and derivations
- [X] T056 [US5] Implement `crates/boxscape-core/src/geom/jumps.rs` (sorted sweep over segments by coordinate then connector id, tiebreaks, merge, suppression, hop shape and size from `jump.shape`/`jump.size` defaults 6000) until T054 and T055 pass; fill `data-model.md ConnectorGeometry.hops` and `Hop.merged`

---

## Phase 9: User Story 7 - Check conformance with published fixtures (Priority: P1)

**Goal**: Exact agreement proven by fixtures, the oracle, and cross-platform CI.

**Independent Test**: The fixture suite and the oracle suite pass, and CI is green on all three operating systems.

- [X] T057 [US7] Write the conformance harness `crates/boxscape-core/tests/geom_conformance.rs`: discover every `examples/geometry/*.boxscape.yaml`, load with zero diagnostics, resolve, and compare to the sibling `.geometry.json` byte for byte; a missing expected file fails; rewriting expected files is not offered by the harness
- [X] T058 (partly: empty-fit, cross-container, short-final-segment; the rest are covered by named unit tests in tests/geom_*.rs; coincident ends and hop-on-hop remain unit-tested only) [P] [US7] Hand-derive and write the edge-case fixtures required by spec G-080 in `examples/geometry/`: `edge-empty-fit.boxscape.yaml` (empty fit container, zero-size element), `edge-fill-none.boxscape.yaml` (fill with no leftover space, `min` equal to `max`), `edge-cross-container.boxscape.yaml` (connector between containers, owner space), `edge-coincident-ends.boxscape.yaml` (ends on the same point, ends on opposite sides of one element), `edge-hop-on-hop.boxscape.yaml`, `edge-short-final-segment.boxscape.yaml` (`route.marker_clearance`), with expected files and derivations; every edge case listed in the spec has a fixture or a named test
- [X] T059 (oracle in tests/support/geom_oracle.rs, comparison in tests/geom_oracle.rs: rounding, even spacing positions and ordering via resolve; marker/curve oracles not written) [P] [US7] Write the independent oracle `crates/boxscape-core/tests/support/oracle.rs` **from `contracts/` only, without reading `crates/boxscape-core/src/geom/`**: rounding helpers, `round_sqrt`, spacing positions, cubic control points and point evaluation, marker transforms; and `crates/boxscape-core/tests/geom_oracle.rs` comparing it to the resolver over generated inputs; every disagreement is first resolved as a contract fix (spec G-083)
- [X] T060 (1,000 byte-identical resolutions in tests/geom_properties.rs; declaration-order independence in tests/geom_oracle.rs; BTreeMap-only iteration, so no shuffling hook) [P] [US7] Write the determinism and order-independence tests in `crates/boxscape-core/tests/geom_properties.rs`: 1,000 resolutions with shuffled internal iteration produce identical bytes (SC-004); sibling and connector reordering (SC-007)
- [X] T061 (resolve of 5,000 elements + 4,999 connectors: 0.47 s release; found and fixed an O(elements) style lookup per connector, 15 s before) [P] [US7] Write the performance test `crates/boxscape-core/tests/geom_perf.rs` (ignored in debug, run with `--release` in CI): 5,000 elements with connectors resolve in under 5 seconds (SC-005), mirroring `tests/perf.rs`; add a CI step in `.github/workflows/ci.yml` only if the existing release test step does not run it
- [X] T062 (CI green on Linux, macOS and Windows for PR #2 at dc47a8c; CI steps added: docs drift and release perf on Linux; green-on-three-OS confirmation needs a push, not done) [US7] Add the `geom_conformance` and `geom_oracle` suites to the CI matrix check (no change if `cargo test --workspace --all-features` already runs them); confirm CI is green on Linux, macOS, and Windows on the pushed branch (INV-D1); also add `cargo xtask docs && git diff --exit-code website/` to the `rust` job in `.github/workflows/ci.yml` (Linux only) so generated reference pages cannot drift (INV-Q2)
- [X] T063 (extreme sizes, percent and nesting; tests/geom_properties.rs) [US7] Fuzz-style property test in `crates/boxscape-core/tests/geom_properties.rs`: random valid documents with extreme sizes, percent chains, and deep nesting never panic, never exceed `limit.work` without the structured error, and never overflow silently (INV-S1, INV-S2)

---

## Phase 10: Documentation, Polish, and Cross-Cutting Concerns

**Purpose**: Exhaustive documentation with examples (Constitution Principle VIII, INV-Q4, INV-Q5), final gates.

- [X] T064 (geometry.md generated: contracts + code tables; ellipse@deg stays with feature 005) Extend `crates/xtask/src/docs.rs` to generate `website/src/content/docs/format/reference/geometry.md` (rounding points, constants and defaults, shape anchor tables, marker table, resolved-result field reference, resolution order) from the named constants and tables of contracts/numerics-and-text.md N4 (read from `boxscape_core::geom`, never retyped), the contracts, and the metrics file headers
- [X] T065 [P] Write the hand-written guide pages in `website/src/content/docs/format/`: `resolving-geometry.mdx` (what resolution is, units and precision, all-or-nothing), `text-and-measurement.mdx`, `layout-in-depth.mdx` (fill, flow, grid, overflow), `anchors-and-spacing.mdx` (even spacing and how to share a point), `routes-and-jumps.mdx` (default routes, waypoints, curves, hops), `markers.mdx`; each embeds fixtures from `examples/geometry/` via `?raw` imports with `<Code>`, with their resolved output
- [X] T066 (tests/doc_coverage.rs: geometry_reference_and_fixtures_are_documented) [P] Update the generated error reference for the three new codes and the changed `route.bad_segment`, `layout.cycle`, `anchor.coincident` entries by re-running `cargo xtask docs`; verify `crates/boxscape-core/tests/doc_coverage.rs` covers the new properties, tokens (`route.stub`, `jump.size`, `jump.shape`, `marker.size`, `line.height`), diagnostic codes, anchors, markers, and rounding points; extend it so each documented fixture is executed (INV-Q4, INV-Q5)
- [X] T067 [P] Update `README.md` (resolution capability summary, determinism and integer-only guarantee, link to the docs), `AGENTS.md` repository layout (`geom/`, `examples/geometry/`), `examples/README.md` (geometry fixtures and the hand-derivation rule), `schemas/README.md` (geometry schema), the website sidebar in `website/astro.config.mjs`, and the `.agents/skills/boxscape-format/SKILL.md` skill (spacing rule, sharing a point, long routes, all-or-nothing)
- [X] T068 (stale 3-segment/side-midpoint wording fixed in guides and 001 anchors contract; 001 algorithms A3/A7 are marked superseded) [P] Grep the docs, examples, README, website and skills for stale statements: "at most 3 segments", "three segments", `libm`, "side midpoint" for bare side names, `route.entry_direction`, `[provisional]` in the 002 contracts; fix each (AGENTS.md "grep the docs for names you renamed or removed")
- [X] T069 (all pass except the `cargo xtask metrics` drift check, which needs the pinned fonts and was not run) Run all quality gates: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `cargo test --release -p boxscape-core --test geom_perf -- --ignored`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo xtask schemas && git diff --exit-code schemas/`, `cargo xtask docs && git diff --exit-code website/`, `cargo xtask metrics` drift check, `cargo deny check`, `cargo audit` (no dependency change expected), `cd website && npm ci && npm run build`; fix every failure
- [X] T070 Run the `quickstart.md` validation steps 1 to 6 and record the results in `specs/002-geometry-resolution/checklists/requirements.md` notes; update spec and plan status to Implemented
- [X] T071 (converge run twice; CI green on PR #2) Run `/speckit-analyze` and `/speckit-converge` as final checks; confirm CI is green across Linux, macOS, and Windows on the pushed branch

---

## Dependencies & Execution Order

- **Phase 1** → **Phase 2** (blocks everything) → **Phase 3 (US2)** → **Phase 4 (US1)** → Phases 5 to 8 (US3, US4, US6, US5) → **Phase 9 (US7)** → **Phase 10**.
- US2 must precede US1's text wiring. US3 needs US1 (element boxes). US4 needs US3 (attachment points). US6 (markers) needs US4 (final segments). US5 (jumps) needs US4 (paths and labels) and US6 (marker bases for suppression), so markers are built before jumps.
- Within each story: fixture and test tasks (marked [P]) first and seen failing; then implementation; then wire into `geom/mod.rs`.
- T017 (font verification) blocks T020 and T021.
- T015 and T016 amend merged 001 artifacts and code; they are independent of the geometry code and can be done any time in Phase 2.

### Parallel opportunities

- Phase 2: T004, T006, T008, T010, T015 together.
- Each story's test and fixture tasks are all [P] (different files): for example US1 T024 to T029; US3 T035 to T038; US4 T043 to T046 and T049.
- Documentation tasks T065 to T068 in parallel after T064.

## Implementation Strategy

- **MVP**: Phases 1 to 4 (US2 and US1): exact boxes, text, slots, overflow, cycles for any document. Stop and validate with the quickstart (steps 1 and 3).
- **Increment 2**: US3 and US4 (anchors, spacing, routes): connectors resolve. 
- **Increment 3**: US6 and US5 (markers, then jumps).
- **Increment 4**: US7 and documentation: oracle, determinism, performance, cross-platform CI, generated and hand-written docs.
- Spec defects found while deriving fixtures are fixed in `spec.md` and `contracts/` before the code (spec G-083).

## Phase 11: Convergence

- [X] T072 (done for shapes: anchors-all-shapes; container kinds with slots depend on theme text sizes that cannot be derived by hand, so they stay covered by tests/geom_layout_explicit.rs with the test theme) Add hand-derived conformance fixtures for every built-in shape and container type (anchors on rectangle, rounded, ellipse, diamond, cylinder; group, card, panel, lane slots) to `examples/geometry/` with expected files, per G-080 (partial)
- [X] T073 (markers-all: 52 outlines checked against the M2 table; route-facing/same-direction/behind/self-loop/opposite-sides/curve; jump-override/merged/suppressed; waypoints and pinned routes stay in tests/geom_route_steered.rs) Add a hand-derived `markers-all` fixture (every catalog marker, four directions) and fixtures for default routes (facing, same direction, perpendicular, behind, waypoints, pinned, self-loop, curve) and jumps (overrides, merged, suppressed, hop-on-hop), per G-080 and US7/AC1 (partial)
- [X] T074 (edge-fill-none, edge-coincident-ends, edge-collinear-overlap, route-opposite-sides; `min` greater than `max` is a validation error, not a resolution case) Add the remaining edge-case fixtures named in the spec: fill with no or negative leftover space, `min` greater than `max`, coincident ends, ends on opposite sides of one element, collinear overlap, per G-080 (partial)
- [X] T075 Extend the independent oracle to cubic control points, curve points and marker transforms, written from `contracts/` only, per US7/AC2 and SC-009 (partial)
- [X] T076 Raise `anchor.coincident` when geometry is resolved (ends within `ALIGNED_TOLERANCE` on one element through different spellings), with test-first coverage, per G-044 and the 001 diagnostic (partial)
- [X] T077 (fonts fetched from the pinned URLs, zip and file SHA-256 verified; regeneration produced no change) Run `cargo xtask metrics` against the pinned fonts and confirm no drift in `geom/metrics/`, per G-081 and T4 (missing)
- [X] T078 (PR #2, dc47a8c: all four checks pass) Push-dependent: confirm CI is green on Linux, macOS and Windows for `002-geometry-resolution` and fix any platform difference, per SC-004 and INV-D1 (missing)

## Phase 12: Convergence (documentation completeness)

- [X] T079 (15 new fixtures incl. text-wrap, layout-justify-align, fill-min-max, jump-shapes, route-pins, route-waypoints, route-stub-exit-straight, label-align, marker-size, text-align-weight, layout-flow-order; all hand-derived and shown in the guides) Add executed geometry fixtures, each hand-derived and shown in a guide page, for every geometry-affecting property still without one: `max-width` and wrapped text, `marker.size`, `jump.shape` (`arc`, `gap`, `square`), `route.via`, `route.segments` pins (fixed, percent, relative, `start ± n`, `end ± n`), `layout` `align`, `justify` and `overflow`, fill with `min` and `max`, label `align` and offsets, per INV-Q4 and INV-Q5 (missing)
- [X] T080 (doc_coverage: every_geometry_property_has_an_executed_fixture_and_a_guide_mention) Strengthen `tests/doc_coverage.rs`: every style property, layout property and route property used by resolution must appear in at least one `examples/geometry/*.boxscape.yaml` fixture and in a guide page, not merely somewhere in the docs (partial)
- [X] T081 (geometry.md: code tables first, then each contract with its fixtures) Rewrite `website/.../reference/geometry.md` generation so each rule has a heading, the defaults and rounding points come first, and every table row links to the fixture that exercises it, instead of concatenating contracts verbatim (partial)
- [X] T082 (container-slots fixture with slots.theme.yaml; example harnesses now preload example themes) Document container kinds and slots (`group`, `card`, `panel`, `lane`) with a worked, executed example using a theme whose slot sizes are hand-derivable, per G-082 (missing)

- [X] T083 Verify both ends of diagonal straight connectors against their hand-derived marker geometry and re-render the shape anchors example (INV-D1, markers.md M1 and M5).
