# Tasks: Box Text Zones and Badges

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Conventions**: `[P]` = can run in parallel (different files). `[US#]` = user story. Every behavior task starts with a failing test (red) and states the invariant. Commit after each task or small group, with the task ID, only when fmt, clippy, test and doc pass (website build when `website/` changed). Snapshot/PNG changes are reviewed one by one; never blanket-accepted. Hand-derive fixture values in comments. Never push.

## Phase 0: Baseline and part infrastructure

- [x] T001 Record baseline: run all gates and note test, fixture and snapshot counts at the top of `migration.md`; list in it every `Body::Box` construction/match site (grep) so the model change in T007 is complete.
- [x] T002 RED: selector tests: `::badge` and `::zone` parse, a slotted rule matches only a subject with that slot, `box` rules never match a part subject (FR-010, 003 rules). GREEN: add `badge`, `zone` to `SLOTS` in `theme/selector.rs`.
- [x] T003 RED then GREEN: cascade test for a part subject: effective style starts from the box's inherited text properties, then rules, then the part's inline style; non-inherited box properties (fill, padding, radius) do not flow in (contract part-styling). Implement `part_style(box_style, part_subject, inline)` in the theme cascade; no behavior change for existing elements.
- [x] T004 [P] (done with its first user: `radius.pill` in T009, `text.gap` in T027, because doc-coverage demands an example per property and token) RED then GREEN: `text.gap` style property (length at least 0, default `$space.2`, not inherited): property catalog, parse, validation, reference entry, doc-coverage red until T031. Token `radius.pill` = 999 in the default theme (`catalog.rs` purpose).
- [x] T005 [P] (each code is registered by the task that raises it: T008, T014, T020, because the error catalog demands an example per code) RED then GREEN: diagnostics `schema.unsupported_position`, `schema.unsupported_property`, `layout.badge_overlap` registered with message, hint and example slots in `diag.rs`; error-reference generator lists them; example files in `examples/errors/` are added by the tasks that raise them.

**Checkpoint**: parts exist in the cascade; nothing user-visible changed (SC-005: all fixtures and snapshots unchanged).

## Phase 1: Badge with a string value (US1, FR-006 to FR-016a, FR-021, FR-022)

- [x] T006 [US1] RED: model/parse/validate/round-trip tests for `badge: "3"`: string form, empty string (`schema.bad_value`), newline (`schema.bad_value`, hint to shorten, FR-011), `badge` on a `text` element or container (`schema.unknown_property`), canonical form writes the string (INV-M1), all problems reported in one pass (INV-I4). Extend the proptest generator to emit `badge`.
- [x] T007 [US1] Model: `Position` (nine, reading order), `Part`, `PartMap`, `Body::Box { shape, text, badge }` with `badge: Option<PartMap>` and `text` migrated from `Option<String>` to `Option<PartMap>` (plain string stays the single `center` part; every T001 site updated; behavior unchanged). Parse the badge string in `from_node.rs`; emit in `canon.rs`; regenerate schemas (`cargo xtask schemas`).
- [x] T008 [US1] RED then GREEN: validate badge position per shape (FR-007): default `top-right` accepted on rectangle and rounded; diamond, ellipse and cylinders reject it with `schema.unsupported_position` listing `top, right, bottom, left` (Story 1 scenario 6). Add `examples/errors/schema.unsupported_position.invalid.yaml`.
- [x] T009 [US1] Theme: `box::badge` look and `.H::badge` for the seven hues in default, compact, vivid and night; contrast test for a badge on each hue; pinned theme hash updated deliberately (`tests/theme_builtin_pinned.rs`).
- [x] T010 [US1] RED: hand-derived geometry fixtures with `plain.theme.yaml` plus badge rules: rectangle top-right (160 x 40 at origin; scenario 1), rounded corner radius 14 (the 45 degree point), side midpoint, ellipse `top`, odd-size box, long text, plus a table test over every shape x every position (accepted positions equal `anchors::anchor`, every other position raises `schema.unsupported_position`; SC-001). Expected `badges.top-right.box` and `.text`; the box rectangle is unchanged (SC-002).
- [x] T011 [US1] GREEN: badge size from text and part padding, position from `anchors::anchor`, origin by `rdiv`; compute after element geometry; `ElementGeometry.badges` skip-if-empty (`geom/result.rs`); two boxes differing only by a badge resolve equal, also `size: fit` (scenario 4), tested across flow, stack, grid and free layout (SC-002); flow, stack and grid ignore badges.
- [x] T012 [US1] RED then GREEN: canvas bounds include badges (scenario 2) and a `clip` ancestor clips them.
- [x] T013 [US1] RED then GREEN: render badges after connectors (FR-014a), pill fill and text with part style; snapshot of `examples/text/badge.boxscape.yaml` reviewed one by one.
- [x] T014 [US1] RED then GREEN: `layout.badge_overlap` when the badge rect intersects the box text block (scenario 5); example `examples/errors/layout.badge_overlap.invalid.yaml` (valid examples must have zero diagnostics, so the warning lives only under `errors/`); named box and position in the message.
- [x] T015 [US1] RED then GREEN: connector end at a badge (contract badge-connectors): side attachment, fixed `anchor`, two spread ends with one inside the badge; a loop over all four approach sides asserting no published end lies inside the pill (SC-003); published attachment and anchors unchanged; fixtures under `examples/geometry/badge-connector-*.boxscape.yaml`.
- [x] T016 [US1] RED then GREEN: `route.crosses_element` for a route crossing a foreign badge, own and ancestor ends exempt (FR-016a); fixture.
- [x] T017 [US1] Docs for Phase 1 in the same change: `examples/text/badge.boxscape.yaml` and `badge-connector.boxscape.yaml` (executed by the examples test), reference entries (`badge`, `box::badge`, `radius.pill`, new codes), `boxscape-format` skill and guide section, README mention. Gates, website build, commit. Confirm every existing fixture and snapshot is unchanged (SC-005).

**Checkpoint**: US1 works end to end and is shippable alone.

## Phase 2: Map forms and zone styling (US2, FR-001 to FR-005, FR-009, FR-017 placement, FR-021, FR-025)

- [x] T018 [US2] RED: parse/validate/canonical tests for maps: all nine keys, unknown key (`schema.bad_enum` naming `start`/`end` belong to `anchor`, scenario 4), duplicate key, empty map and empty value (`schema.bad_value`), reading-order output regardless of input order, `{center: X}`, `{center: {text: X}}` and `X` canonicalize to `X`, `{top-right: "3"}` badge to `"3"`, mapping value `{text, class, style}` key order, unknown mapping key (`schema.unknown_property`). Property round-trip (INV-M1).
- [x] T019 [US2] GREEN: parse and emit map forms for `text` and `badge` (R1, R2); position per shape for `text` (FR-003: diamond and ellipse only `center`, scenario 3); badge position keys beyond the default.
- [x] T020 [US2] RED then GREEN: `style` allow-lists (R5): `schema.unsupported_property` for `fill` on a zone (scenario 7) and for non-allowed badge properties; hints list the allowed set; add `examples/errors/schema.unsupported_property.invalid.yaml`; token references in part styles resolve and unknown ones report as elsewhere.
- [x] T021 [US2] RED: hand-derived fixtures for zone placement at a fixed size (200 x 100): `top-left`+`bottom`, `left`+`center`+`right` row, all nine, cylinder body area, diamond center only (scenario 1). `texts` published for every position, `center` included, and `text` keeps the center text; plain-string documents byte-identical (SC-005).
- [x] T022 [US2] GREEN: place zones (FR-017) in the content area using the existing text content rectangle; the center zone reuses the current `node.text` path; wrap per zone at the row width; `texts` skip-if-empty.
- [x] T023 [US2] RED then GREEN: zone `class` and `style` take part in measurement and rendering; built-in `muted` and `small` classes (`.muted`, `.muted::zone`, `.muted::badge`, `.small`, ...) in all four themes; scenario 6 fixture; contrast test for `muted`; theme hash updated deliberately.
- [x] T024 [US2] RED then GREEN: multiple badges (scenario 5): per position pill, painting order of FR-014a, overlap warning per badge; `badge` and `text` at the same position (edge case).
- [x] T025 [US2] Docs for Phase 2: examples `examples/text/zones.boxscape.yaml`, `badges.boxscape.yaml` (several badge colors by class and by style), reference entries (every position, both forms, allow-lists), skill and guide; snapshots reviewed one by one. Gates, website build, commit.

## Phase 3: Fit sizing for text zones (US3, FR-017 to FR-020)

- [x] T026 [US3] RED: hand-derived fit fixtures (contract text-zones tables): lone `top-left` (scenario 4, uneven padding is expected), lone `bottom`, `top-left`+`bottom` (scenario 1), `left`+`right` row (scenario 2), `left`+`center` (scenario 3, centered text stays centered), `left`+`center`+`right`, `center` with `top` and `bottom`, mixed font sizes via zone `style`, `text.gap: 0` and a larger gap, `size: [fit, 200]` one axis only.
- [x] T027 [US3] GREEN: measure zones at their own font, row and column needs per contract, `text.gap` from the box style, fit extents per axis; the single plain text path stays byte-identical (SC-005); cylinders and diamonds keep their existing padding and cap rules.
- [x] T028 [US3] RED then GREEN: wrapping within a shared row (zone wrap width) on a fixed-width box; `layout.text_overflow` for any zone that does not fit on a fixed axis (scenario 5, FR-020).
- [x] T029 [P] [US3] Property tests: fit boxes with random zone sets never overlap zone rectangles and always contain them (INV-D1 determinism: two resolutions byte-identical); layout invariant for badges (equal box sizes with and without).
- [x] T030 [US3] Docs for Phase 3: `examples/text/zones-fit.boxscape.yaml`, reference entry for `text.gap` with the lone-text rule explained, guide and skill; snapshot review. Gates, website build, commit.

## Phase 4: Close-out (US4, FR-022, FR-023)

- [x] T031 [US4] Extend `tests/doc_coverage.rs`: every position name, both defaults, `text.gap`, `radius.pill`, `muted`, `small`, `box::badge`, `box::zone`, and each new diagnostic code has a reference entry and an executed example; red first, green with the docs. Every documented example loads with zero diagnostics (SC-006).
- [x] T032 [US4] `cargo xtask schemas` and `cargo xtask docs`; no drift; update 002 `layout.md` and `routes-and-jumps.md` and 003 rule notes with a pointer to the 006 contracts; README, website guide pages, `boxscape-format` skill.
- [x] T033 [US4] Perf check: the 5,000-element tests still pass within their budget with badges and zones on a share of boxes (FR-024, Principle VI); add a bounded-input test (nine texts, eight badges per box, long strings).
- [x] T034 [US4] Final gates: fmt, clippy, test, doc, deny (no dependency change expected), `cd website && npm ci && npm run build`; grep the docs for renamed or removed names; verify `git diff main -- crates/*/tests/snapshots examples/geometry` shows no change to any pre-existing snapshot or fixture except deliberate hash pins (SC-005); update `migration.md` with each snapshot verdict. Commit.
- [x] T035 Adversarial review of the branch (skill `adversarial-review`), fix findings test-first, and commit.

## Dependencies

- T002 to T005 before everything. T007 before T008 to T016. T011 before T012 to T016. Phase 2 needs Phase 1. T022 before T023, T024. Phase 3 needs T022. T031 to T034 last.
- Parallel: T004, T005; T029 beside T027, T028.

## Phase 5: Convergence

- [X] T036 Make a badge on a box used as slot content (which has no id) either draw it or raise a validation diagnostic with a hint and example, instead of accepting it silently and drawing nothing (reproduced: a container slot `title` holding `{type: box, text: Hi, badge: "3"}` renders with no diagnostic); then update the limit note in `website/.../badges-and-text-zones.mdx` per FR-006, FR-022 (partial)
