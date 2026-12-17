# Tasks: Element Anchors and Default Sizing

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/)

**Conventions**: `[P]` = can run in parallel (different files). `[US#]` = user story. Every behavior task starts with a failing test (red) and states the invariant. Commit after each task or small group, with the task ID, only when fmt, clippy, test and doc pass (website build when `website/` changed). Snapshot/PNG changes are reviewed one by one; never blanket-accepted.

## Phase 0: Setup

- [x] T001 Record baseline: run all quality gates on `main`-equivalent state and note counts (tests, fixtures, snapshots) at the top of `migration.md`.
- [x] T002 [P] Inventory British spellings: list every word from the grep inventory (research R8) and count per word and per top-level directory into `migration.md` ("Inventory").

## Phase 1: en-US spelling (US0, FR-028 to FR-032) - blocking

- [x] T003 [US0] RED: add `OLD_SPELLINGS` table (empty body compiles) and `tests/spelling.rs` guard (R8 S3); it fails listing hundreds of hits. Add the allow-list file.
- [x] T004 [US0] RED: tests that `align: centre`, `$colour.fill.blue`, `text.colour`, `class: [grey]` and anchor `centre` each produce the existing error code plus a hint starting "Spelling is en-US: use '...'" (`schema.bad_enum`, unknown token, unknown property); add error examples under `examples/errors/` (`spelling.*.invalid.yaml`, expected diagnostics files in the existing format).
- [x] T005 [US0] Implement mechanical rename script (kept in `crates/xtask`? no: a one-off in the scratchpad, not committed) and apply it to Rust sources, built-in themes, examples, fixtures, expected files, docs, website content, README, AGENTS.md, skills and specs. Word table per research R8; capitalization and plural forms handled.
- [x] T006 [US0] Fill `OLD_SPELLINGS` and wire the hint into the diagnostics paths for enum, property, token and class (T004 green).
- [x] T007 [US0] Regenerate generated files: `cargo xtask schemas`, `cargo xtask docs`; run tests; review every changed snapshot/expected/hash diff: it must be purely the rename. Update the pinned built-in theme hashes deliberately.
- [x] T008 [US0] Gates (fmt, clippy, test, doc, deny, website build) and commit "refactor: en-US spelling (T003-T008)".

**Checkpoint**: no behavior changed; the tree is en-US.

## Phase 2: Theme versions, size tokens and blue default (US2, FR-009 to FR-018)

- [x] T009 [US2] RED: tests (a) `BASE == "boxscape/default@1"`, no `@2` reference resolves, retirement hints name `@1`; (b) token namespace `size` accepts a number or `fit` and rejects other values (`schema.wrong_type`) in `tokens.rs`; (c) `size.box.width`/`size.box.height` appear in the token listing with kind `size` and a purpose (INV-Q5); (d) `compact` width 120.
- [x] T010 [US2] Collapse themes: move `default-v2`/`compact-v2` content into `default`/`compact` (version 1), delete the `-v2` files, change `BASE`, `BUILTIN`, `RETIRED`; rewrite every `@2` reference (grep). Add `size.box.*` tokens to default (160, fit) and compact (120).
- [x] T011 [US2] Implement `size` namespace in `tokens.rs`, catalog entries and purposes in `catalogue.rs`.
- [x] T012 [US2] RED then GREEN: geometry tests: unsized box is 160 wide with fitted height; `size: [fit, fit]` fits; `size: [200, auto]` is 200 × fit; theme token override via diagram `tokens:`; `size: [$size.box.width, $size.box.height]` resolves with `fit` meaning fit; text wraps at 160 minus padding; empty box keeps width; `align: stretch` still stretches a default-sized box; a `text` element and container ignore the tokens (contract D1 to D3). Implement in `layout.rs` `rule()` and the stretch test.
- [x] T013 [US2] RED then GREEN: default theme `box` rule uses the blue fill and ink; contrast test covers default, `vivid`, `night` box defaults; 003's "unstyled box is neutral" tests are updated deliberately.
- [x] T014 [US2] Update `examples/geometry/plain.theme.yaml` with `tokens: size.box.width: fit, size.box.height: fit` and its comment; confirm all 38 existing geometry fixtures are unchanged (SC-003 style check). Update other theme fixtures (`slots.theme.yaml`).
- [x] T015 [US2] Review and update affected snapshots, PNGs and examples one by one (record each in `migration.md` with a verdict); update conformance expected files that depended on gray/auto-width.
- [x] T016 [US2] Gates and commit.

## Phase 3: Element anchor (US1, US4; FR-001 to FR-008, FR-019 to FR-022, FR-039, FR-040)

- [x] T017 [US4] RED: parse/validate/round-trip tests: valid pair, wrong shape (`schema.wrong_type`), unknown value (`schema.bad_enum` listing `start`, `center`, `end`), `left`/`top` words get the hint, `anchor` on a slot element and a connector (`schema.unknown_property`), all-problems-in-one-pass (INV-I4), canonical form puts `anchor` after `at` and keeps a written default (INV-M1).
- [x] T018 [US4] Add `Place` and `Element.anchor` in `model/element.rs`; parse in `from_node.rs` (property list, `ValueCtx`), validation, YAML emitter order; schema regenerated (`cargo xtask schemas`) and doc-coverage test extended (property, three values, nine combinations documented) - red until Phase 5 docs.
- [x] T019 [P] [US4] Extend `tests/support/generate.rs` proptest generator to emit `anchor`; round-trip property (INV-M1).
- [x] T020 [US1] RED: `geom_layout_anchor.rs`: the nine-row table from contract A2 (box 160 × 40 at `[100, 100]`); odd sizes (`size: [161, 41]`, `size: [0.001, 0.001]`); fractional `at`; percent `at`; relative `at` (`b.right + 8`); nested container; `text` and `container` elements (default and each anchor); min/max-size clamp then anchor; anchor point equals `at` for all nine combos (proptest, INV-D1). Hand-derive expected values in comments.
- [x] T021 [US1] (same commit as T023, because the new default breaks the fixtures until they carry explicit anchors) Implement anchor offsets in `pos_uncached` (offset by size on that axis), `at_coord` helper, relative-size rule A5; keep percent/relative semantics (contract A3). GREEN.
- [x] T022 [US1] RED then GREEN: no-`at` placement (contract A4): `plan_none` positions at `−offset`; stack/flow/grid ignore `anchor` (test: same geometry with and without it); fixed-size container with a centered no-`at` child reports `layout.overflow`. **Done as:** fixtures `anchor-all-nine`, `anchor-no-at` (geometry); odd size, relative size and stack-ignored are covered by unit tests in `geom_layout_anchor.rs` rather than separate fixtures.
- [x] T023 [US1] Add `anchor: [start, start]` to every geometry fixture and example element that has `at` and relied on top-left meaning; confirm expected JSON unchanged (no edits to `*.geometry.json` yet). Add new fixtures: `anchor-all-nine` (or nine small ones), `anchor-odd-size`, `anchor-no-at`, `anchor-relative-size`, `anchor-in-stack-ignored`, each with hand-derived expected geometry and header derivation comments.
- [x] T024 [US1] Review PNG/snapshot/example changes from this phase one by one (migration list); fix examples whose `at` relative references (`api.left`) now need an anchor to express intent.
- [x] T025 Gates and commit.

## Phase 4: Panning containers (US3, US6; FR-033 to FR-037)

- [x] T026 [US6] RED: `geom_pan.rs` and fixtures `pan-basic`, `pan-add-left`, `pan-far-from-origin`, `pan-fixed-axis`, `pan-mixed-flow-and-explicit`, `pan-min-size`, `pan-empty`, `pan-nested`: expected container boxes, children positions and `origin` hand-derived; properties: adding a child never changes other children's offsets (proptest, P6); stack/flow/grid-only containers resolve as before.
- [x] T027 [US6] RED: relative `at`/size to a **sibling** (and a sibling's descendant) inside a panning axis resolves correctly, and the offset to the sibling is unchanged when a third child is added at negative coordinates; relative `at`/size to an element **outside**, to the container, or to an ancestor gives `layout.cycle` with the hint (contract P4); `examples/errors/layout.cycle.pan-relative.invalid.yaml` + expected diagnostics; percent behavior unchanged.
- [x] T028 [US6] (same commit as T029, because tight bounds change the container fixtures) Implement `local_coord` for relative values whose target is inside the container, bounds in `natural_uncached`, `Q::Pan`, `content_offset` pan shift, tight bounds for `none` mode, `Budget::spend` in every new loop (INV-S1), no overflow warning on panning axes (`warnings()`), and `ElementGeometry.origin` in `finish()` (+ schema).
- [x] T029 [US6] Re-derive by hand the 11 container fixtures' expected geometry (new `origin`, tight bounds); migrate `nested-cards` and other examples that used relative `at` inside fit containers; record each in `migration.md`.
- [x] T030 [US3] Container default anchor/size tests (US3 scenarios 1 to 3): center-anchored container with `at` and children; fixed-size container with an anchor.
- [x] T031 Review snapshots/PNGs; gates; commit.

## Phase 5: Documentation and examples (Principle VIII, INV-Q4, INV-Q5; FR-023 to FR-027)

- [x] T032 [P] Reference entries generated: `cargo xtask docs` extended for `anchor` (property, values, default), `size.*` tokens, `origin` field, spelling table; extend `doc_coverage.rs` for each (red first).
- [x] T033 [P] Hand-written guides: new "Placing elements: anchors and panning" page (concepts, the nine points, no-`at`, relative size, panning, migration from top-left `at`), update `layout-and-containers`, `layout-in-depth`, `themes-and-palette`, `styling-and-themes`, `versioning`, `first-diagram`, `canonical-form`, connector anchor pages (terminology: *connector anchor* vs *element anchor*).
- [x] T034 [P] Examples (each executed by tests and rendered): `examples/layout/anchors-nine.boxscape.yaml`, `anchor-center-default`, `default-box-sizes`, `panning-add-left`, `anchor-in-stack-ignored`; error examples for FR-019, FR-029, panning cycle. Website pairs each with its PNG (existing mechanism). **Done as:** examples are the geometry fixtures `anchor-all-nine`, `anchor-no-at`, `pan-add-left`, plus `layout/default-box-sizes` and the panning case in `errors/layout.cycle.invalid.yaml`; no separate `anchor-in-stack-ignored` example.
- [x] T035 README, `.agents/skills/boxscape-format/SKILL.md`, `examples/README.md`, `examples/geometry/README.md`: update (anchor, defaults, spelling, `@1`).
- [x] T035a Grep CLI help text, MCP tool descriptions and schema descriptions for the old meaning of `at`, old spellings and `@2`; update them and the snapshot tests of `--help`/tool listings (INV-C5, INV-I6).
- [x] T036 Update superseded spec artifacts: 001 `contracts/anchors.md` terminology note and `value-forms.md` (`at`), 002 `contracts/layout.md` L2, L6, L10 amendments, 003 spec/migration note (blue), 004 FR-004 note (withdrawn): each with a pointer to 005.
- [x] T037 Fill `migration.md` completely (rename list, fixtures, snapshots, deferred item).
- [x] T038 Stale-name sweep (`migration.md` and the spelling allow-list are the only permitted hits): grep docs and code for `centre|colour|grey|@2|-v2`, "top-left of the element" meanings of `at`, old default-size statements; fix; run quickstart steps 1 to 11 and record results in `quickstart.md`.
- [x] T039 Website: `cd website && npm ci && npm run build`; confirm generated reference matches the binary (INV-Q2).

## Phase 6: Convergence

- [x] T040 Run all gates (fmt, clippy `-D warnings`, test, doc, deny, audit if deps changed, schema drift, website build).
- [ ] T041 `speckit-converge`/analysis against the spec; append any unbuilt work as tasks and complete them.
- [ ] T042 Final review of all changed PNGs and expected files against `migration.md`; confirm no blanket accepts.

## Dependencies

Phase 0 → 1 (blocking) → 2 → 3 → 4 → 5 → 6. Within a phase tasks run in order unless `[P]`. T032 to T034 may start as soon as Phase 3 exposes the property, but their final form needs Phase 4.

## MVP

Phases 1 to 3 (spelling, default sizes and blue, anchor) deliver the anchor and defaults; Phase 4 (panning) completes US6 and US3; Phase 5 is required for done.

## Phase 7: Convergence

- [x] T043 Add `doc_coverage.rs` assertions that the generated reference documents the `size.box.width` and `size.box.height` tokens and the `origin` field of resolved geometry per FR-024 (partial)
- [x] T044 Add hand-derived geometry fixtures `anchor-odd-size`, `anchor-relative-size` and `anchor-in-stack-ignored`, with expected JSON, per FR-027 (partial)

## Phase 8: Default auto-layout (FR-042, owner request after Phase 7)

- [x] T045 Spec, contract A4 and 002 L10 amended: containers and the root default to `flow` row; `at` children leave the flow.
- [x] T046 RED/GREEN: `geom_layout_anchor` tests for the default flow and an explicit `mode: none` no-`at` case; `anchor-no-at` fixture rewritten (hand derivation in the file).
- [x] T047 Audit every example, rendered image and doc statement for correctness under the new defaults; fix examples that misrepresent their topic; review each snapshot.

## Phase 9: Connector label room (FR-043)

- [x] T048 Spec FR-043 and `contracts/connector-gap.md` (owner decisions: per pair, facing sides only).
- [x] T049 RED/GREEN `geom_connector_gap.rs` (6 tests); `connector_gap` in `geom/layout/connect.rs`, used by `plan_lines` for gaps, wrapping and cursor advance.
- [x] T050 Example `layout/connector-room`, guide section, generated reference includes the contract.

## Phase 10: Layout audit fixes (FR-044 to FR-047)

- [x] T051 D1: authored order preserved (IndexMap for `elements`/`children`), canonical form and flow order follow it; 001 yaml-subset rule 2 amended; tests and conformance expected files re-blessed (reviewed).
- [x] T052 D2: the root takes the container `gap`.
- [x] T053 D3: `fill_estimate` breaks the fill/fit cycle in stack and flow.
- [x] T054 D6: cycle messages and hint.
- [x] T055 Re-audit: the visual snapshot test passes unchanged (no example relied on alphabetical order or a gapless root); scenarios A, P4 and P5 re-rendered and viewed.

## Phase 11: Diamond text area (FR-048)

- [x] T056 RED/GREEN `geom_layout_text.rs` (3 tests); `shape == diamond` halves the text area in `text_layout_uncached`, `natural_uncached` and the overflow check.
- [x] T057 Contract D6, example `shapes/diamond-fit`, guide paragraph.

## Phase 12: Boxes on tinted containers (FR-049)

- [x] T058 RED `theme_surface.rs`: unclassed box on a classed container, explicit class kept, unclassed container unchanged, nested depth.
- [x] T059 GREEN base-theme rules (D7); recompute pinned theme hashes; review every changed snapshot.
- [x] T060 Docs: guide paragraph, example `containers/tinted-groups`, re-grep for statements that say boxes are always blue.

## Phase 13: Cylinders (FR-050, FR-051)

- [x] T061 RED/GREEN `geom_anchors`, `geom_side_fraction`, `render::tests` (one-contour fill, end face); shape `cylinder-horizontal` by transposing the upright cylinder; `Anchor::{Leftcenter, Rightcenter}`.
- [x] T062 Contract `cylinders.md`, example `shapes/cylinders`, docs and skill text; review every changed snapshot (five existing cylinder images change: the hole at the top is gone).

- [x] T063 RED/GREEN `geom_connectors.rs` (4 tests); the far cap's connector ends attach to the outline, the visible face keeps its cap center (FR-052, contract C4).

- [x] T064 RED/GREEN `geom_layout_text.rs` (6 tests): cylinder text centered in the body, `fit` leaves room for the caps, wrapping and overflow use the body (FR-053, contract C5); review changed fixtures and snapshots.

## Phase 14: Cylinder padding and label backgrounds (FR-054, FR-055)

- [x] T065 RED/GREEN `theme_surface.rs`: implicit `shape-*` class and the smaller cylinder padding in the base theme.
- [x] T066 RED/GREEN `render::tests` (surface under a label, translucent blend, padding); `label.fill` and `label.padding` properties; container surfaces recorded while drawing.
- [x] T067 Contract `connector-labels.md`, example `connectors/label-backgrounds`, guide text, theme-rules implicit-class note; re-pin the default theme hash; review changed snapshots.

## Phase 15: Label gap instead of a background fill (FR-055, revised)

User feedback: cut the line under a label and fill nothing, so a label never paints over a box or a tint.

- [x] T068 Spec FR-055 and `connector-labels.md` rewritten: the line is cut by `label.padding`; `label.fill` and the surface lookup are removed.
- [x] T069 RED/GREEN `render::tests`: the cut mask clears the padded label rects and keeps the rest; remove `surface_under`, `composite`, `surfaces` and the `label.fill` property.
- [x] T070 Docs: example `connectors/label-backgrounds` renamed to `label-gaps`, guide section, regenerated reference and schemas; review changed snapshots; gates.

## Phase 16: Swim lanes (FR-056 to FR-059, owner request after the lanes exercise)

- [x] T071 Spec FR-056 to FR-059 and `contracts/swim-lanes.md`; amend 002 `routes-and-jumps.md` (crossing containers) and the `lane` note in `theme-rules.md`.
- [x] T072 RED/GREEN `geom_slot_text.rs`: a `direction: column` slot is turned (node swap, `rotate: 270`, band placement); renderer draws it turned; `lane.header` in the default theme; fixture `container-slots` re-derived.
- [x] T073 RED/GREEN: `route.crosses_element` skips containers (`geom_route_steered.rs`).
- [x] T074 RED/GREEN: `layout.overflow` message with extents (S4).
- [x] T075 Docs: swim-lane example and guide section, content-box and percent-centering notes, `boxscape-format` skill, regenerated reference and schemas; review snapshots; gates.

## Phase 17: Slot bands at the edge (FR-060, owner feedback)

User feedback: container titles sit awkwardly inside the padding; bring them close to the container edge.

- [x] T076 Spec FR-060 and `swim-lanes.md` S5; amend 002 `layout.md` L7.
- [x] T077 RED/GREEN `geom_slot_edge.rs`: bands from the edge, content offset `max(pad, reserve)`, fit size without double padding.
- [x] T078 Docs, regenerated reference, snapshot review (default-theme renders), gates.
