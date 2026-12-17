---

description: "Task list for 003-modern-themes"
---

# Tasks: Modern Built-in Themes

**Input**: `specs/003-modern-themes/` (plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md)

**Scope**: Replace the three built-in themes with `default`, `compact`, `vivid`, `night`; implicit default base; `route.radius` and derived `corners` geometry; token listing; retirement diagnostic; migration of every example, fixture, test and doc. Gradients (US6, P3) are split out unless the owner says otherwise. Out of scope: rendering, CLI, MCP.

**Tests**: written first (Constitution IV). Each test task is seen failing for the right reason before its implementation task. Rounded-bend fixtures carry a hand derivation in their header comment, as in feature 002; expected JSON is never taken from the code under test without being checked against the derivation.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: parallel (different files, no dependency on an incomplete task)
- **[Story]**: US1 default look, US2 rounded elbows, US3 compact and stacking, US4 vivid and night, US5 retirement and migration, US7 token listing, US6 gradients (P3)
- Constrained fields are cited as `data-model.md Entity.field`.
- Pushing needs the user's explicit permission (AGENTS.md). Commit per task or coherent group once the quality gates pass, task IDs in the message.
- Quality gates: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --all-features -- -D warnings`; `cargo test --workspace --all-features`; `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`; `cargo xtask docs` and `cargo xtask schemas` with no drift; `cd website && npm run build` when `website/` changed.

---

## Phase 1: Setup

- [X] T001 Confirm the working tree is on `003-modern-themes` rebased on `main` and run all quality gates once as the baseline; record failures (none expected).
- [X] T002 [P] List every file naming a retired theme or relying on the bare baseline: `grep -rln "boxscape/\(light\|dark\|mono\)@1"` over `examples/`, `crates/`, `specs/`, `website/src/`, `README.md`, `AGENTS.md`, `.agents/skills/`; save the list as `specs/003-modern-themes/migration.md` (the migration note, filled in as tasks complete).

---

## Phase 2: Foundational (blocks every story)

**Goal**: the repository is green with only `boxscape/default@1` as a built-in, the implicit base in force, and the retired names rejected. Stories US2 to US7 then add to it.

### Tests first

- [X] T003 [P] [US1] Test `crates/boxscape-core/tests/theme_builtin_look.rs`: with no theme, a box has fill `#f1f5f9`, stroke `none`, radius 12; a container has stroke `#e2e8f0` width 1, radius 18, padding 24, gap 24; a connector has `route.radius` 10 (`data-model.md` default rules). Fails: theme absent.
- [X] T004 [P] [US1] Test in `crates/boxscape-core/tests/theme_stack.rs`: a stack with no `theme` equals `[boxscape/default@1]`; naming `default` later does not change the result (contracts/builtin-themes.md rule 2). Fails.
- [X] T005 [P] [US5] Test `crates/boxscape-core/tests/theme_retired.rs`: `boxscape/light@1`, `boxscape/dark@1`, `boxscape/mono@1` each fail with `ref.retired_theme`, hint names the replacement, reported together with other errors (spec US5, FR-013). Fails: code absent.
- [X] T006 [P] [US2] Test in `crates/boxscape-core/tests/theme_values.rs`: `route.radius` accepts `0`, `10`, `$radius.connector`; rejects `-1`, `"x"` with `schema.wrong_type` (FR-008). Fails: unknown property.

### Implementation

- [X] T007 [US5] Add `ref.retired_theme` to `crates/boxscape-core/src/diag.rs` with description, example in `crates/boxscape-core/src/error_example.rs`, and the catalogue test entry in `crates/boxscape-core/tests/error_catalogue.rs`.
- [X] T008 [US2] Add property `route.radius` (Length) to `crates/boxscape-core/src/theme/style.rs`; confirm `radius.*` tokens are accepted; update the property reference expectations.
- [X] T009 [US1] Create `crates/boxscape-core/src/theme/builtin/default.theme.yaml` with the tokens and rules of `data-model.md` (tokens for colour, space, radius, stroke, font, marker, jump; rules for box, container, text, connector and the seven hue classes; slot layouts carried over).
- [X] T010 [US5] In `crates/boxscape-core/src/theme/extends.rs`: replace `BUILTIN` with `[default]`; add the retired-name check before `ref.unknown_theme`; include `boxscape/default@1` first in `resolve` (research R3).
- [X] T011 [US5] Delete `light.theme.yaml`, `dark.theme.yaml`, `mono.theme.yaml`; update `crates/boxscape-core/tests/theme_builtin_pinned.rs` to the new list and hashes.
- [X] T012 [US1] Make T003 to T006 pass. Add `crates/boxscape-core/tests/theme_builtin_slots.rs` expectations for the carried-over slot layouts.

### Migration (US5), one commit per group

- [X] T013 [US5] Create `examples/geometry/plain.theme.yaml` restoring the old bare values for every geometry-relevant property (padding, gap, margin, stroke.width, radius, font.family/size, line.height, marker.size, jump.size, route.stub); document it in `examples/geometry/README.md`.
- [X] T014 [US5] Point every `examples/geometry/*.boxscape.yaml` at `./plain.theme.yaml` (extends via the diagram's `theme` list); run `cargo test -p boxscape-core --test geom_conformance` and confirm the expected JSON is unchanged. Any file whose numbers change is re-derived by hand, header updated, and listed in `migration.md` (SC-003).
- [X] T015a [P] [US5] Update theme tests that name retired themes: `theme_cascade.rs`, `theme_extends.rs`, `theme_switch.rs`, `theme_scoped.rs`, `theme_values.rs`, `value_static.rs`. Green before moving on; commit.
- [X] T015b [P] [US5] Update `connectors.rs`, `perf.rs`, `support/generate.rs` and other non-geometry tests that name retired themes. Green; commit.
- [X] T015c [P] [US5] Update every `geom_*.rs` that builds a diagram inline so it loads `plain.theme.yaml` or sets properties explicitly (no snapshot accepted blindly). Green; commit.
- [X] T016 [P] [US5] Update conformance cases under `crates/boxscape-core/tests/conformance/` (`us3-*`, `us4-*`, `us5-*`, `us9-*`): inputs, canonical files, `diagnostics.json`; review each diff.
- [X] T017 [P] [US5] Update `examples/` that name retired themes (`shapes/anchors`, `containers/nested-cards`, `layout/containers-and-sizing`, `themed/architecture-light` renamed `architecture-default`, `themed/architecture-dark` temporarily pointed at `boxscape/default@1` under the name `architecture-night-pending` (renamed and moved to `night` in T035), `connectors/*`, `styling/*`, `themes/acme.theme.yaml`); fix `canonical` forms with `BOXSCAPE_BLESS=1` loops as in 002.
- [X] T018 [US5] Regenerate: `cargo xtask schemas`, `cargo xtask docs`; fix `doc_coverage.rs` expectations; run all gates. Commit the generated artifacts separately from hand edits: "chore: regenerate reference and schemas (T018)".

**Checkpoint**: green repository with one built-in.

---

## Phase 3: User Story 2 - Rounded connector elbows (P1)

**Goal**: `route.radius` produces derived `corners`; radius 0 output unchanged.

- [X] T019 [US2] Write `specs/003-modern-themes/contracts/connector-rounding.md` fixture list into hand-derived fixtures `examples/geometry/round-*.boxscape.yaml` (single elbow with room; radius above half segment; two adjacent bends with short middle segment; bend beside a hop; radius 0; curve route with radius; self-loop; marker on short final segment), each with a `# Hand derivation` header and expected `.geometry.json` with `corners` (data-model.md `Corner.bend`, `Corner.from`, `Corner.control`, `Corner.to`).
- [X] T020 [P] [US2] Extend `crates/boxscape-core/tests/support/geom_oracle.rs` with an independent `trim_distance` and `quad_point` written from the contract, and add `crates/boxscape-core/tests/geom_rounding_oracle.rs` comparing it to resolver output over the fixtures and a property test (corner distances never exceed half segments; no corner touches a hop; radius 0 gives no `corners`).
- [X] T021 [US2] Run T019 and T020 and see them fail (field absent).
- [X] T022 [US2] Add `Corner` and `ConnectorGeometry.corners` (`skip_serializing_if` empty) to `crates/boxscape-core/src/geom/result.rs`; schema regenerated.
- [X] T023 [US2] Implement `crates/boxscape-core/src/geom/corners.rs` (`corners_for(path, hops, radius, clearances)`) with exact integer arithmetic, checked ops and named floor rounding; call it from `crates/boxscape-core/src/geom/layout/connect.rs` after hops and markers are known; read `route.radius` through `effective_connector_style`.
- [X] T024 [US2] Make T019 and T020 pass; run the whole 002 fixture set to prove radius-0 output is byte-identical (SC-003) and the release perf test still passes.
- [X] T025 [US2] Docs: extend `crates/xtask/src/docs.rs` geometry page with the rounding contract and fixture list; add `website/src/content/docs/format/rounded-corners.mdx` (guide, executed example, diagram of trim points) wired into the sidebar and `format/index.mdx`; update `connectors-and-anchors.mdx` and `routes-and-jumps.mdx`; update `crates/boxscape-core/tests/doc_coverage.rs` so `route.radius` and `corners` must be documented.

---

## Phase 4: User Story 7 - Token listing (P1)

**Goal**: agents can enumerate every token with purpose.

- [X] T026 [P] [US7] Test `crates/boxscape-core/tests/token_listing.rs`: for `[default]` the listing is sorted and complete, every palette token has a purpose, `source` set for reference-valued tokens, origin correct; Coverage test: every token any built-in defines has a catalogue entry and vice versa (INV-Q5).
- [X] T027 [US7] Implement `crates/boxscape-core/src/theme/catalogue.rs` (static purposes for every token of data-model.md) and `token_listing` plus `TokenInfo` (data-model.md `TokenInfo.name`, `.kind`, `.value`, `.source`, `.purpose`, `.origin`); export from `theme/mod.rs`; derive `JsonSchema` and add `schemas/token-listing.schema.json` via `xtask schemas`.
- [X] T028 [US7] Unknown-token diagnostic hint lists valid token names for the namespace (US7 AC4): test in `theme_values.rs`, change in `crates/boxscape-core/src/theme/` where unknown tokens are reported.
- [X] T029 [US7] Docs: `xtask docs` themes page lists per built-in every token with value and purpose, and a palette table with fill, ink and contrast ratio; guide `website/src/content/docs/format/themes-and-palette.mdx` (how an agent discovers and uses tokens and hue classes), executed example `examples/themes/palette-classes.boxscape.yaml`.

---

## Phase 5: User Story 3 - Compact and stacking (P1)

- [X] T030 [P] [US3] Tests `crates/boxscape-core/tests/theme_overrides_pure.rs` (override files contain only `tokens:`; compact touches only `space, radius, stroke, font (not font.base), marker, jump`) and extend `theme_stack.rs`: `[compact]` equals `[default, compact]`; `[compact, default]` equals `[default, compact]`; `[default, compact, vivid]` applies both; a size comparison fixture: three nested containers, ten boxes, `[default, compact]` bounding area at most 70% of default (SC-002; the 70% threshold is provisional: if the measured ratio misses, adjust the compact values or the spec threshold and record the evidence in `research.md`), and a fractional `font.size` (10.5) measurement check proving text width scales exactly and deterministically. Fail: file absent.
- [X] T031 [US3] Create `crates/boxscape-core/src/theme/builtin/compact.theme.yaml` (values from data-model.md), register `boxscape/compact@1`, pin hash, make T030 pass.
- [X] T032 [US3] Docs and example: `examples/themes/compact.boxscape.yaml`, `examples/themes/stacked.boxscape.yaml` (default + compact + vivid), website "stacking themes" section, generated reference.

---

## Phase 6: User Story 4 - Vivid and night (P2)

- [X] T033 [P] [US4] Tests (including the `[default, vivid]` token listing: colour origins become `boxscape/vivid@1`, in `token_listing.rs`): `crates/boxscape-core/tests/theme_contrast.rs` (WCAG ratio in test code, at least 4.5 for every ink/fill pair and text on canvas, container fill, grey fill; for default, default+vivid, default+night); extend `theme_overrides_pure.rs` (vivid, night colour-only; same colour token names as default); `theme_palette.rs` (`class: [blue]` fill `#dbeafe`; with vivid `#2563eb` without a diagram edit). Fail: files absent.
- [X] T034 [US4] Create `vivid.theme.yaml` and `night.theme.yaml` (values from data-model.md), register `boxscape/vivid@1` and `boxscape/night@1`, pin hashes, make T033 pass.
- [X] T035 [US4] Examples `examples/themes/vivid.boxscape.yaml`, `examples/themes/night.boxscape.yaml`; rename `architecture-night-pending` to `architecture-night` and point it at `boxscape/night@1`; generated reference and guide updated.
- [X] T036 [US4] Update retirement hint (`ref.retired_theme` for `dark@1`: "add boxscape/night@1") and its test.

---

## Phase 7: User Story 6 - Gradient fills (P3)

- [X] T037 [US6] Decision task: unless the owner asks to include gradients here, record in `spec.md` (Assumptions) and `research.md` R8 that gradients move to feature 004, confirm FR-016, FR-017 and US6 stay marked as deferred (already marked in spec.md) and out of this feature's definition of done, and leave the sketch in R8 as the starting point. If the owner asks to include them, stop and run `$speckit-clarify` on US6 first.

---

## Phase 8: Polish and documentation (US5)

- [X] T038 [P] Update `README.md`, `AGENTS.md`, `examples/README.md`, `schemas/README.md`, `.agents/skills/boxscape-format/SKILL.md` (themes, stacking rule, `route.radius`, token discovery, retired names) and `website/src/content/docs/format/styling-and-themes.mdx`, `versioning.mdx`, `first-diagram.mdx`.
- [X] T039 [P] Update older spec artifacts that describe current behaviour: `specs/001-diagram-file-format/contracts/theme-rules.md` and `data-model.md` (built-in list, implicit base, `route.radius`) with a pointer to this feature; leave history sections intact. Also update `specs/002-geometry-resolution/contracts/resolved-geometry.md` and `data-model.md` for the optional `corners` field (result `schema_version` stays `"1"`: additive, absent when unused) and 002 `spec.md` Out-of-scope note.
- [X] T040 Doc coverage: extend `doc_coverage.rs` so every built-in token, built-in theme, `route.radius`, `corners` and `ref.retired_theme` must have a reference entry and an executed example (INV-Q5).
- [X] T041 Stale-name sweep: the quickstart step 8 `grep` returns only the retirement diagnostic, its documentation and `migration.md`; fix anything else (SC-005). Finish `migration.md` (fixtures re-derived, files renamed).
- [X] T042 Full quality gates, `cargo deny check`, `cargo audit`, website build, release perf test; run every quickstart step and record results in `checklists/requirements.md`.
- [X] T043 Run `$speckit-converge`; fix findings. Ask the user before pushing the branch or opening the PR (stacked PR not needed now: PR #2 is merged, base is `main`).

---

## Dependencies

- Phase 1 then Phase 2 (blocks all). Phase 3 (US2), Phase 4 (US7) and Phases 5 and 6 depend only on Phase 2; US7's vivid assertions wait for T034. Phase 8 last.
- Within a phase: tests before implementation; T009 before T010; T013 before T014; T022 before T023; T031 and T034 each depend on the pinned-hash test update pattern from T011.

## Parallel examples

- T003 to T006 (four test files).
- T015a, T015b, T015c, T016, T017 (different directories) after T013 and T014.
- Phases 3 and 4 can run in parallel after Phase 2 (different modules), though a single worker should finish US2 first because it is required by the owner.

## Implementation strategy

MVP is Phase 2 (green repository, new default look) plus Phase 3 (rounded elbows): the two things you asked to be required. Then token listing, compact, vivid and night. Gradients stay out until you decide.

## Phase 9: Convergence

- [X] T044 Generated themes reference lists every rule (selector and properties) and every container slot layout of each built-in, and `doc_coverage.rs` fails when a built-in rule or slot layout has no entry, per SC-006 and FR-014 (partial)

## Phase 10: Convergence

- [X] T045 Exercise the quickstart default-look example in the style assertions per SC-001 (partial)
- [X] T046 Compare resolved rounding fixtures and quadratic samples with the independent oracle per SC-004 and T020 (partial)
- [X] T047 Compute hop clearance in linear work across segments and hops per plan VI and INV-S1 (partial)

## Phase 11: Visual regression coverage

- [X] T048 Require one matching image per diagram, detect stale images and test hostile text per SC-009.
- [X] T049 Draw resolved examples and review the individual vector baselines per SC-009.
- [X] T050 Document gallery access, comparison and selective snapshot review per INV-Q4.
- [X] T051 Correct non-resolving and overlapping presentation examples found by T048, retaining the hand-derived geometry fixtures (SC-009).
