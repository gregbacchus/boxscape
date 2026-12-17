---

description: "Task list for 001-diagram-file-format (format core)"
---

# Tasks: Diagram File Format (format core)

**Input**: Design documents from `/specs/001-diagram-file-format/`

**Prerequisites**: plan.md, spec.md (Feature Scope and Roadmap), research.md, data-model.md, contracts/, quickstart.md

**Scope**: Feature 001 only: syntax, canonical form, versioning, model for `box`, `text`, `container`, `connector` (data and validity), value-form grammar and static checks, themes and cascade, validation, generated JSON Schema, docs and examples. Geometry resolution is feature 002; tables/ERD 003; callouts 004; mind maps, icons, SVG 005 (spec tags `[→ 00N]`).

**Tests**: Included and written **first** (Constitution Principle IV, NON-NEGOTIABLE): each test task must be seen failing for the right reason before its implementation task begins.

**Organization**: Tasks are grouped by user story. Story phases follow spec priority: US1, US2, US3 (P1), then US4, US5, US9 (P2). US6 to US8 and US10 belong to later features.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: User story label (US1, US2, US3, US4, US5, US9)
- All paths are relative to the repository root. `crates/boxscape-core` is written `core/` in prose only; tasks use full paths.
- Constrained fields are cited as `data-model.md Entity.field`; the data model is the canonical definition.
- Commit after each completed task or coherent group once the quality gates pass (AGENTS.md); put the task IDs in the commit message.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Dependencies, crate skeleton, test harness, CI.

- [X] T001 Add `serde` (derive), `serde_json`, `schemars`, `thiserror` and dev-dependencies `insta`, `proptest`, `saphyr-parser`, `diffy` to `[workspace.dependencies]` in `Cargo.toml` and reference them from `crates/boxscape-core/Cargo.toml`; run `cargo deny check` and confirm every new licence is permitted by `deny.toml` (research R11, R1)
- [X] T002 [P] Create the `xtask` crate in `crates/xtask/Cargo.toml` and `crates/xtask/src/main.rs` (`publish = false`, subcommands `schemas` and `docs` as stubs) and add the alias `xtask = "run -p xtask --"` in `.cargo/config.toml`
- [X] T003 [P] Create the module skeleton with module-level docs in `crates/boxscape-core/src/` (`limits.rs`, `diag.rs`, `value.rs`, `canon.rs`, `resolver.rs`, `schema.rs`, `yaml/mod.rs`, `model/mod.rs`, `validate/mod.rs`, `theme/mod.rs`) so `cargo clippy` and `cargo doc` pass with `missing_docs`
- [X] T004 [P] Create the fixture harness `crates/boxscape-core/tests/conformance.rs` that walks `crates/boxscape-core/tests/conformance/*/` (`input.boxscape.yaml`, `canonical.boxscape.yaml`, `diagnostics.json`) and every `examples/**/*.boxscape.yaml`, plus the convention doc `crates/boxscape-core/tests/conformance/README.md` (quickstart.md section 2); add `.gitattributes` forcing `eol=lf` for `*.yaml`, `*.json`, and `*.md` so byte-exact fixtures pass on the Windows CI runner
- [X] T005 Update `.github/workflows/ci.yml`: run the Rust job on an `ubuntu-latest`/`macos-latest`/`windows-latest` matrix (the schema-drift step is added in T080, once the generator exists)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Diagnostics, limits, ids, numbers, and the restricted-YAML parser/emitter that every story depends on.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [X] T006 [P] Write failing tests for `Diagnostic` JSON shape and deterministic ordering by (line, path, code) in `crates/boxscape-core/src/diag.rs` (contracts/errors.md)
- [X] T007 Implement `Diagnostic`, `Severity`, `Location`, `related`, the `Code` constants for every code group in contracts/errors.md, `sort_diagnostics`, and the `ValidationReport { schema_version, diagnostics }` envelope (INV-C3) in `crates/boxscape-core/src/diag.rs` (serde + schemars derives)
- [X] T008 [P] Write failing tests for `Limits` defaults and breach diagnostics (`limit.*`) in `crates/boxscape-core/src/limits.rs` (research R9)
- [X] T009 Implement `Limits` with the research R9 defaults (including the deterministic work budget that replaces wall time in the pure core, `limit.work`) and check helpers returning `limit.*` diagnostics in `crates/boxscape-core/src/limits.rs`
- [X] T010 [P] Write failing tests for the `Id` newtype (charset `^[A-Za-z][A-Za-z0-9_-]{0,63}$`, reserved separators `. @ + %` rejected) in `crates/boxscape-core/src/model/id.rs`
- [X] T011 Implement `Id` per data-model.md Conventions (IDs) in `crates/boxscape-core/src/model/id.rs`, returning `id.invalid` diagnostics
- [X] T012 [P] Write failing tests for `Num` (at most 3 decimals → `number.precision`, magnitude ≤ 10⁷ → `number.range`, shortest canonical formatting, `-0` → `0`) in `crates/boxscape-core/src/value.rs`
- [X] T013 Implement `Num` (i64 thousandths) with parse and canonical format in `crates/boxscape-core/src/value.rs` (contracts/value-forms.md Numbers and units)
- [X] T014 [P] Write failing tests for the YAML subset accept/reject table in `crates/boxscape-core/tests/yaml_subset.rs`: every rejected construct and code in contracts/yaml-subset.md (`syntax.tab`, `yaml.anchor`, `yaml.alias`, `yaml.merge`, `yaml.tag`, `yaml.flow`, `yaml.multidoc`, `yaml.directive`, `yaml.duplicate_key`, `yaml.complex_key`, `yaml.folded`), BOM/CRLF warnings, located line and column, short flow pairs of 2 to 4 scalars accepted
- [X] T015 Implement the `Node` tree (map, sequence, scalar with original style) with `Span` and attached leading/trailing comments in `crates/boxscape-core/src/yaml/node.rs`
- [X] T016 Implement the lexer (indentation, comment capture, plain/single/double-quoted scalars with escapes, literal block scalars, size, depth, and work-budget limits) in `crates/boxscape-core/src/yaml/lexer.rs`
- [X] T017 Implement the parser producing `Node` plus diagnostics for every rejected construct (collect all, continue after errors; one optional leading `---` dropped) in `crates/boxscape-core/src/yaml/parser.rs`
- [X] T018 [P] Write failing tests for emitter quoting and layout in `crates/boxscape-core/tests/yaml_emit.rs`: always quote `yes no on off null ~ 1e3 0777 0x1F .5`, leading special characters, `: ` and ` #`; literal block for newlines; no wrapping; short flow pairs; 2-space indent; one final newline; one blank line between top-level sections
- [X] T019 Implement the emitter (Node → canonical text, comment re-emission) in `crates/boxscape-core/src/yaml/emitter.rs`
- [X] T020 [P] Write the oracle test in `crates/boxscape-core/tests/parser_oracle.rs`: every emitter output parses to the same structure under `saphyr-parser`, and `parse(emit(node)) == node` (research R1)
- [X] T021 [P] Write the proptest in `crates/boxscape-core/tests/parser_fuzz.rs`: arbitrary bytes never panic, limits are honoured, no unbounded recursion (INV-S2, INV-S1)
- [X] T022 Implement the `Resolver` trait and `InMemoryResolver` (theme text, named assets; no I/O) in `crates/boxscape-core/src/resolver.rs` with inline tests (research R6, INV-D2)
- [X] T023 Expose the parse entry point `parse(bytes, &Limits) -> Parsed { node, diagnostics }` with docs in `crates/boxscape-core/src/lib.rs`

**Checkpoint**: Foundation ready; the oracle and fuzz tests pass; user stories can begin.

---

## Phase 3: User Story 1 - Author a basic diagram with explicit layout (Priority: P1) 🎯 MVP

**Goal**: An agent can write a diagram of boxes, text, and connectors, and a tool loads and validates it with every problem reported in one pass.

**Independent Test**: Load a three-box, two-connector fixture and get no diagnostics; load a fixture with a missing connector target and a duplicate id and get both diagnostics, located, with a hint (spec US1 scenarios 1 and 2).

### Tests for User Story 1

- [X] T024 [P] [US1] Add fixture `crates/boxscape-core/tests/conformance/us1-basic/` (`input.boxscape.yaml`: three boxes, two labelled connectors; expected canonical text; `diagnostics.json` empty)
- [X] T025 [P] [US1] Add fixture `crates/boxscape-core/tests/conformance/us1-broken-refs/` (connector to a missing element with a near-miss name, plus a duplicate id; expected `ref.unknown_element` with hint and `id.duplicate`, both in one pass)
- [X] T026 [P] [US1] Write failing tests for the value-form grammar in `crates/boxscape-core/src/value.rs`: fixed, `"N%"`, `"ref.anchor + 16"`, `"start + 20"`, `"end - 20"`, keywords `fit`/`fill`/`auto`, tokens `$name`, spaces required around the sign, `value.bad_form` otherwise (contracts/value-forms.md)

### Implementation for User Story 1

- [X] T027 [US1] Implement `Value` (Fixed, Percent, Relative, EndRelative, Keyword) and `Ref` (`id[.part…][@fraction]`) parsing and formatting in `crates/boxscape-core/src/value.rs` (FR-011a, FR-011b)
- [X] T028 [P] [US1] Implement the diagram root and header in `crates/boxscape-core/src/model/diagram.rs` citing data-model.md `Diagram.boxscape`, `Diagram.title`, `Diagram.description`, `Diagram.source`, `Diagram.theme`, `Diagram.tokens`, `Diagram.styles`, `Diagram.canvas`, `Diagram.elements`, `Diagram.connectors` (serde + schemars; field order is the canonical order; use `BTreeMap`/`IndexMap`, never `HashMap`, for any collection that reaches output, INV-D3); also create the `Rule` and `Style` value types in `crates/boxscape-core/src/model/theme.rs` that `Diagram.styles` and `Element.style` reference, extended in T047
- [X] T029 [US1] Implement common element properties and the `box` and `text` types in `crates/boxscape-core/src/model/element.rs` citing data-model.md `Element.type`, `Element.class`, `Element.name`, `Element.description`, `Element.shape`, `Element.text`, `Element.at`, `Element.size`, `Element.min-size`, `Element.max-size`, `Element.margin`, `Element.order`, `Element.z`, `Element.meta`, `Element.style` and the box shapes (FR-008a); `container` is added to the element enum by T059; element types owned by later features are rejected with `schema.bad_enum` and a hint naming the feature
- [X] T030 [P] [US1] Implement the basic connector model in `crates/boxscape-core/src/model/connector.rs` citing data-model.md `Connector.from`, `Connector.to`, `Connector.labels` (attachment strings kept as parsed `Ref`s; full route and end data arrive in US5)
- [X] T031 [US1] Implement the hand-written, error-accumulating reader from `Node` to the model (typed-field extraction, not implicit scalar typing; research R2 amendment) with path tracking in `crates/boxscape-core/src/model/from_node.rs`; each model struct has a `FIELDS` table; unknown properties produce `schema.unknown_property`; wrong shapes become `schema.wrong_type`/`schema.bad_enum`/`schema.missing_property` diagnostics with locations, and reading continues after every error
- [X] T032 [US1] Implement `validate()` returning all diagnostics in one pass in `crates/boxscape-core/src/validate/mod.rs` and `crates/boxscape-core/src/validate/references.rs` (`id.duplicate`, `ref.unknown_element` with nearest-name hint of edit distance ≤ 2) plus structural checks such as data-model.md `Element.min-size` ≤ `Element.max-size` per axis (`schema.bad_value`); every validator pass decrements the deterministic work budget (`limit.work`)
- [X] T033 [US1] Implement `load(bytes, &Limits, &dyn Resolver) -> Loaded { diagram, diagnostics }` in `crates/boxscape-core/src/lib.rs` and make the US1 fixtures pass (diagnostics snapshots with `insta`)

**Checkpoint**: US1 is independently testable; this is the MVP.

---

## Phase 4: User Story 2 - Review and merge diagram changes in git (Priority: P1)

**Goal**: Canonical text is deterministic and line-oriented, so one-property edits are one-line diffs and independent edits merge cleanly.

**Independent Test**: In a 50-element fixture, move one element and change one class: the canonical diff touches only those lines; two such edits on different branches merge without conflict (spec US2 scenarios 1 to 3).

### Tests for User Story 2

- [X] T034 [P] [US2] Write the proptest generator in `crates/boxscape-core/tests/support/gen.rs` producing random valid diagrams of boxes, text, and connectors, and the round-trip law test in `crates/boxscape-core/tests/roundtrip.rs` (`parse(canonical(parse(d))) == parse(d)`, canonical idempotence; INV-M1, FR-040)
- [X] T035 [P] [US2] Write the order-independence test in `crates/boxscape-core/tests/canonical_order.rs`: shuffled element order and property order in the input produce byte-identical canonical text (FR-003, US1 scenario 3)
- [X] T036 [P] [US2] Write the edit-locality test in `crates/boxscape-core/tests/locality.rs`: one property change alters at most 3 canonical lines; one element add or remove alters exactly one contiguous block (SC-001, FR-005)
- [X] T037 [P] [US2] Write the merge-cleanliness test in `crates/boxscape-core/tests/locality.rs`: edits to different elements three-way-merge cleanly with `diffy::merge` in at least 95% of 1 000 generated trials (SC-002; no external `git` binary, so the test is hermetic on every CI OS)
- [X] T038 [P] [US2] Write the comment-preservation test in `crates/boxscape-core/tests/comments.rs`: leading and trailing comments survive canonicalisation attached to their node; comments of a deleted node are dropped; comment text is never altered (FR-001b)

### Implementation for User Story 2

- [X] T039 [US2] Carry comments from `Node` to the model in a path-keyed side table in `crates/boxscape-core/src/model/from_node.rs`
- [X] T040 [US2] Implement the canonical writer in `crates/boxscape-core/src/canon.rs`: model → ordered `Node` (maps keyed by id sorted ascending, declared field order, defaults omitted, `class` sorted and de-duplicated, labels sorted by (`at`, text), shortest numbers; order-significant lists keep authored order) with comment re-attachment and no `HashMap` iteration (INV-D3); expose `canonicalize(&Loaded) -> String`
- [X] T041 [US2] Make T034 to T038 pass; add fixtures `crates/boxscape-core/tests/conformance/us2-reorder/` and `us2-comments/` with canonical expectations
- [X] T042 [P] [US2] Add the git-friendly worked example `examples/basic/three-boxes.boxscape.yaml` (canonical form, with comments) used by the conformance harness and the website

**Checkpoint**: US1 and US2 work independently.

---

## Phase 5: User Story 3 - Style through themes instead of inline styling (Priority: P1)

**Goal**: Elements carry classes; themes carry looks; switching the theme reference restyles everything with no element edits.

**Independent Test**: Apply two themes to one fixture; the element data is identical and effective styles differ only through the theme; an inline override beats the theme (spec US3 scenarios 1 to 4, SC-004).

### Tests for User Story 3

- [X] T043 [P] [US3] Write failing tests in `crates/boxscape-core/src/theme/selector.rs` and `crates/boxscape-core/tests/theme_values.rs` for the selector grammar (excluded constructs → `theme.bad_selector`, implicit classes `depth-N`/`kind-*`, specificity ordering) and the style property vocabulary (value types, colour syntax, `theme.unsafe_value`, `schema.wrong_type`) from contracts/theme-rules.md
- [X] T044 [P] [US3] Write failing tests for the cascade in `crates/boxscape-core/tests/theme_cascade.rs`: layer order L1 < L2 < L4, the more local layer wins regardless of specificity, within a layer specificity then source order, per-property merge, inheritance list (FR-019, FR-020b)
- [X] T045 [P] [US3] Write failing tests for `extends` and tokens in `crates/boxscape-core/tests/theme_extends.rs`: ordered override, token merge by name, `theme.cycle`, `limit.extends_depth` (> 8), `ref.unknown_theme` with hint, `theme.token_cycle`
- [X] T046 [P] [US3] Write the SC-004 test in `crates/boxscape-core/tests/theme_switch.rs`: changing only the `theme` reference changes effective styles with zero element edits; inline `style` wins

### Implementation for User Story 3

- [X] T047 [US3] Extend the theme model in `crates/boxscape-core/src/model/theme.rs` (starting from the `Rule`/`Style` types created in T028) citing data-model.md `Theme.theme`, `Theme.version`, `Theme.extends`, `Theme.tokens`, `Theme.rules`, `Theme.containers` and the style property vocabulary
- [X] T048 [US3] Implement selector parsing, implicit classes, and specificity in `crates/boxscape-core/src/theme/selector.rs`
- [X] T049 [P] [US3] Implement token namespaces, `$name` resolution, cycle detection, and token name and value-type validation per data-model.md `Diagram.tokens` (`schema.wrong_type`) in `crates/boxscape-core/src/theme/tokens.rs`
- [X] T050 [US3] Implement ordered `extends` resolution through the `Resolver` (built-in names and external refs) with cycle and depth detection in `crates/boxscape-core/src/theme/extends.rs`
- [X] T051 [US3] Implement the cascade (layers L1, L2, L4; specificity; source order; per-property merge; inheritance) and `effective_style(&Loaded, &Id) -> Style` in `crates/boxscape-core/src/theme/cascade.rs`
- [X] T052 [P] [US3] Author the built-in themes `boxscape/light@1`, `boxscape/dark@1`, `boxscape/mono@1` (tokens, rules for `box`, `text`, `connector`, and slot layouts for `group`, `card`, `panel`, `lane`, using only slot names from FR-015a) in `crates/boxscape-core/src/theme/builtin/{light,dark,mono}.theme.yaml`, embedded with `include_str!`, plus `crates/boxscape-core/tests/theme_builtin_pinned.rs` pinning each canonical text hash so a built-in can never change silently (FR-020a)
- [X] T053 [US3] Implement theme validation in `crates/boxscape-core/src/validate/theme.rs` (`ref.unknown_theme`, `ref.unresolved_external` for `./`-relative theme paths the `Resolver` cannot load, `ref.unknown_class` as warning, `ref.unknown_token`, `theme.bad_selector`, `theme.unsafe_value`, style property vocabulary checks) with nearest-name hints (FR-021)
- [X] T054 [US3] Add fixtures `crates/boxscape-core/tests/conformance/us3-theme-switch/` and `us3-bad-theme/` and make T043 to T046 pass
- [X] T055 [P] [US3] Add themed worked examples `examples/themed/architecture-light.boxscape.yaml` and `architecture-dark.boxscape.yaml` (identical elements, different `theme` reference)

**Checkpoint**: US1, US2, and US3 work independently; P1 scope is complete.

---

## Phase 6: User Story 4 - Lay out contents inside containers (Priority: P2, data and validity only)

**Goal**: Containers, layout properties, slots, scoped stylesheets, and relative references are modelled and validated. Geometry outcomes are feature 002.

**Independent Test**: Load a card, panel, and lane fixture with layout, padding, slots, and relative values and get no diagnostics; load fixtures with an invalid slot and a reference cycle and get located diagnostics (spec US4, data and validity halves).

### Tests for User Story 4

- [X] T056 [P] [US4] Write failing tests in `crates/boxscape-core/tests/containers.rs`: slot sets per kind (FR-015a), `slot.unknown`, layout mode and property enums, padding and margin forms, size keywords and min/max, `clip`, children map
- [X] T057 [P] [US4] Write failing tests in `crates/boxscape-core/tests/value_static.rs` for static value-form checks: relative reference to a missing id or slot (`ref.unknown_element`, `ref.unknown_slot`), cycles (`value.cycle` listing ids), chain depth > 64 (`limit.ref_depth`), unknown token (`ref.unknown_token`) (FR-011c)
- [X] T058 [P] [US4] Write failing tests in `crates/boxscape-core/tests/theme_scoped.rs`: L3 container-scoped stylesheets (nearer ancestor wins, selector outside the subtree warns), theme `containers:` slot layouts cannot add or remove slots (`theme.unknown_slot`)

### Implementation for User Story 4

- [X] T059 [US4] Implement the container model in `crates/boxscape-core/src/model/container.rs` citing data-model.md `Container.kind`, `Container.layout`, `Container.padding`, `Container.clip`, `Container.slots`, `Container.children` with the per-kind slot table (`group`: title; `card`: header, footer; `panel`: title, subtitle; `lane`: header); the `icon` slot is rejected with a hint until feature 005
- [X] T060 [US4] Implement `crates/boxscape-core/src/validate/containers.rs`: slot validity per kind, diagram-wide id uniqueness across nested children, `limit.depth`, `limit.elements`
- [X] T061 [US4] Implement the static value dependency graph (unknown refs, cycles, depth) in `crates/boxscape-core/src/validate/values.rs`; resolution of values is feature 002
- [X] T062 [US4] Extend the cascade with L3 scoped stylesheets and validate theme `containers:` slot layouts in `crates/boxscape-core/src/theme/cascade.rs` and `crates/boxscape-core/src/validate/theme.rs`
- [X] T063 [US4] Add `crates/boxscape-core/tests/theme_builtin_slots.rs` asserting each built-in theme defines slot layouts for every container kind with only valid slot names, that the slot validation of T062 accepts them, and that the pinned hashes of T052 are unchanged (built-ins are never edited after T052; FR-020a)
- [X] T064 [US4] Add fixtures `crates/boxscape-core/tests/conformance/us4-containers/`, `us4-bad-slot/`, `us4-ref-cycle/` and make T056 to T058 pass
- [X] T065 [P] [US4] Add worked example `examples/containers/nested-cards.boxscape.yaml` (card, panel, lane, relative values)

---

## Phase 7: User Story 5 - Connect objects precisely with elbow connectors (Priority: P2, data and validity only)

**Goal**: Attachment grammar, anchor names per shape, route controls, end markers, labels, and jumps are modelled and validated. Anchor geometry, the default route, and hops are feature 002.

**Independent Test**: Four connectors attached to the top of one box at four distinct fractions validate with no diagnostics; an anchor name invalid for the target shape is reported with the valid choices (spec US5 data and validity halves, SC-007 data side).

### Tests for User Story 5

- [X] T066 [P] [US5] Write failing tests for the attachment grammar in `crates/boxscape-core/tests/attachment.rs`: `id[.target-path][.anchor][@fraction]` parse and format, `anchor.fraction_range`, `ref.unknown_anchor` per shape catalogue, `ref.unknown_slot`; row and cell paths rejected with a hint until feature 003 (contracts/anchors.md)
- [X] T067 [P] [US5] Write failing tests for connector route data in `crates/boxscape-core/tests/connectors.rs`: route style enum, `via` waypoints and `segments` with all four value forms, exit and enter enums, `jumps` enum, end-marker catalogue names (FR-029a), label positions (`start`, `mid`, `end`, fraction), `limit.waypoints`, `route.bad_segment`, `anchor.coincident` warning; cardinality markers rejected with a hint until feature 003

### Implementation for User Story 5

- [X] T068 [US5] Implement `Attachment` parsing and the per-shape anchor-name catalogue (rectangle, rounded, ellipse, diamond, cylinder; sides, corners, compass, centre, `ellipse@deg`, cylinder `top-centre`/`bottom-centre`) as data in `crates/boxscape-core/src/model/attachment.rs` (contracts/anchors.md; geometry is feature 002)
- [X] T069 [US5] Extend the connector model in `crates/boxscape-core/src/model/connector.rs` citing data-model.md `Connector.route`, `Connector.ends`, `Connector.jumps` and the end-marker catalogue enum (`arrow`, `arrow-open`, `vee`, `stealth`, `soft`, `chevron`, `double-chevron`, `dot`, `circle`, `square`, `bar`, `diamond`, `diamond-open`)
- [X] T070 [US5] Implement `crates/boxscape-core/src/validate/connectors.rs`: attachment targets exist, anchor valid for the target shape, fraction range, waypoint limit, coincident-attachment warning, route data checks
- [X] T071 [US5] Add fixtures `crates/boxscape-core/tests/conformance/us5-fanout/` (four connectors at `top@0.2` to `top@0.8`) and `us5-bad-anchor/` and make T066 and T067 pass
- [X] T072 [P] [US5] Add worked example `examples/connectors/fan-out.boxscape.yaml` (fractional attachments, waypoints, end markers, labels)

---

## Phase 8: User Story 9 - Tools validate and evolve the format safely (Priority: P2)

**Goal**: Published JSON Schema, one-pass coded diagnostics, version handling, and enforced limits.

**Independent Test**: Validate a file with three distinct mistakes and get three located, coded, hinted diagnostics; validate a future-major file and get `version.unsupported` (spec US9, SC-005, SC-006, SC-010).

### Tests for User Story 9

- [X] T073 [P] [US9] Write the error-catalogue completeness test in `crates/boxscape-core/tests/error_catalogue.rs`: parse `specs/001-diagram-file-format/contracts/errors.md`; every code owned by this feature exists in `Code`, is unique, and is triggered by at least one fixture
- [X] T074 [P] [US9] Write the multi-error fixture and test `crates/boxscape-core/tests/conformance/us9-three-errors/` (three distinct mistakes, three diagnostics with code, line and column, hint; no masking; SC-006)
- [X] T075 [P] [US9] Write version tests in `crates/boxscape-core/tests/version.rs`: `version.missing`, `version.unsupported` (no further interpretation), newer minor with an unknown property → `version.unknown_property` warning, same minor → `schema.unknown_property`
- [X] T076 [P] [US9] Write limit tests in `crates/boxscape-core/tests/limits.rs` for every `limit.*` code (including `limit.work` for the deterministic work budget) with generated oversize inputs: no panic, no hang, bounded memory (INV-S1)
- [X] T077 [P] [US9] Write metadata tests in `crates/boxscape-core/tests/meta.rs`: `meta.no_title` warning; `meta.bad_source` unless an absolute http(s) URL without credentials (data-model.md `Diagram.source`)

### Implementation for User Story 9

- [X] T078 [US9] Implement version handling (data-model.md `Diagram.boxscape` as `"MAJOR.MINOR"`, `version.*` diagnostics, minor-forward-compatible unknown properties) in `crates/boxscape-core/src/model/from_node.rs` and `crates/boxscape-core/src/validate/version.rs`
- [X] T079 [US9] Implement `crates/boxscape-core/src/validate/meta.rs` (`meta.no_title`, `meta.bad_source`) and the shared nearest-name hint helper (edit distance ≤ 2) in `crates/boxscape-core/src/diag.rs`
- [X] T080 [US9] Implement schema generation in `crates/boxscape-core/src/schema.rs` and the `xtask schemas` subcommand writing `schemas/diagram.schema.json`, `schemas/theme.schema.json`, `schemas/diagnostic.schema.json` (committed); update `schemas/README.md`; add the schema-drift step (`cargo xtask schemas && git diff --exit-code schemas/`) to `.github/workflows/ci.yml` replacing its TODO (INV-C1); include the `ValidationReport` envelope schema
- [X] T081 [P] [US9] Write `crates/boxscape-core/tests/schema_drift.rs` asserting the committed schemas equal the generated ones (INV-C1) and that no schema property carries computed geometry (FR-016a: the file never stores resolved positions or sizes)
- [X] T082 [P] [US9] Write the performance test `crates/boxscape-core/tests/perf.rs` (`#[ignore]`, run in release): generated 5 000-element document parses and validates in under 2 s (SC-010)
- [X] T083 [P] [US9] Define the SC-005 agent-trial protocol (prompts, pass criteria, how many trials, who runs them) in `specs/001-diagram-file-format/checklists/agent-trials.md`; trials are manual and run before the feature is declared complete

**Checkpoint**: All in-scope stories work; schema, diagnostics, and limits are enforced.

---

## Phase 9: Documentation, Polish, and Cross-Cutting Concerns

**Purpose**: Exhaustive documentation with examples (Constitution Principle VIII, INV-Q4, INV-Q5), final gates.

- [X] T084 Implement `xtask docs` generating `website/src/content/docs/format/reference/{errors,schema,properties,value-forms,anchors,themes,limits,metadata}.md` (limits from `Limits`, metadata fields from contracts/metadata-embedding.md) from the error catalogue, the generated schemas, and the model, in `crates/xtask/src/main.rs`
- [X] T085 [P] Write the hand-written website pages in `website/src/content/docs/format/` (`index.md` overview, `first-diagram.md`, `canonical-form.md` with git/diff guidance, `layout-and-containers.md` (including coordinate space, units, and the value forms, FR-011d), `styling-and-themes.md`, `connectors-and-anchors.md`, `versioning.md`), each embedding examples from `examples/` rather than copying them
- [X] T086 Complete the worked example set in `examples/` so every element type, property, value form, enum value, anchor name, built-in theme token, and end marker this feature ships appears in at least one example that passes the conformance harness (FR-041 for the core; architecture-style example included, ERD and mind map arrive with 003 and 005)
- [X] T087 Write the INV-Q5 coverage test `crates/boxscape-core/tests/doc_coverage.rs`: enumerate properties and enum values from the generated schema, diagnostic codes, value forms, anchors, and tokens; fail when any lacks a reference entry in `website/src/content/docs/format/reference/` and an example in `examples/`
- [X] T088 [P] Update `README.md` (format summary, link to the website docs), the AGENTS.md repository layout (`crates/xtask`), and the website sidebar in `website/astro.config.mjs`; run `cd website && npm ci && npm run build` (INV-Q2)
- [X] T089 [P] Create the project skill `.agents/skills/boxscape-format/SKILL.md` for authoring agents (how to write, validate, and canonicalise a diagram), distilled from the website docs; add a row to the AGENTS.md skills table
- [X] T090 Run all quality gates (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo deny check`, `cargo xtask schemas && git diff --exit-code schemas/`) and fix findings
- [X] T091 Run the quickstart.md validation steps 1 to 6, 8, and 9 and record the results in `specs/001-diagram-file-format/checklists/requirements.md` notes; update spec and plan status
- [ ] T092 Run the SC-005 agent trials from `specs/001-diagram-file-format/checklists/agent-trials.md` and record the results; adjust docs and diagnostics hints where trials fail

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: depends on Setup; blocks all stories.
- **US1 (Phase 3)**: depends on Foundational. MVP.
- **US2 (Phase 4)**: depends on US1 (needs the model and loader).
- **US3 (Phase 5)**: depends on US1; independent of US2 except for the canonical writer used in fixtures (T054 expectations), so start after T040.
- **US4 (Phase 6)**: depends on US3 (cascade L3, theme slot layouts) and US1.
- **US5 (Phase 7)**: depends on US1; independent of US3 and US4 (can run in parallel with them after US1).
- **US9 (Phase 8)**: tests T073 to T077 can start after US1; T080 (schema) needs the model types from US1, US3, US4, and US5 to be final; T078 and T079 can start after US1.
- **Polish (Phase 9)**: depends on all stories; T084 and T087 need the schema (T080).

### Within Each Story

Write the tests first and watch them fail; then models; then validation and services; then fixtures; then examples. Commit when the gates pass.

### Parallel Opportunities

- Setup: T002, T003, T004 in parallel after T001.
- Foundational: the test tasks T006, T008, T010, T012, T014, T018 are parallel to each other; T020 and T021 in parallel once T019 and T017 exist.
- US1: T024, T025, T026 in parallel; T028 and T030 in parallel, then T029 (it uses the `Rule`/`Style` types from T028).
- US2: T034 to T038 in parallel.
- US3: T043 to T046 in parallel; T049 and T052 in parallel with T048.
- US4 and US5 can proceed in parallel by different contributors once US1 is complete; they touch different files except `model/connector.rs` and `validate/mod.rs` (coordinate).
- US9 tests T073 to T077, T081 to T083 in parallel.

### Parallel Example: User Story 1

```text
Task: "Add fixture us1-basic in crates/boxscape-core/tests/conformance/us1-basic/"
Task: "Add fixture us1-broken-refs in crates/boxscape-core/tests/conformance/us1-broken-refs/"
Task: "Write value-form grammar tests in crates/boxscape-core/src/value.rs"
Task: "Implement diagram root in crates/boxscape-core/src/model/diagram.rs"
Task: "Implement element/box/text in crates/boxscape-core/src/model/element.rs"
Task: "Implement basic connector in crates/boxscape-core/src/model/connector.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Phase 1 Setup, Phase 2 Foundational (parser, emitter, diagnostics, limits).
2. Phase 3 US1: load and validate a basic diagram. **Stop and validate** with the US1 fixtures.

### Incremental Delivery

1. US2 makes the format diff-friendly (the headline constraint); demo with the locality and merge tests.
2. US3 adds theming; demo SC-004.
3. US4 and US5 add container and connector data and validation (parallel).
4. US9 closes with schema, versioning, limits, and the agent trials.
5. Phase 9 delivers the exhaustive documentation with executed examples; the feature is complete only when INV-Q5 passes.

### Notes

- This feature ships no rendering, no geometry, and no CLI or MCP surface; each later feature (002 to 005) extends the format by a minor version and its own docs.
- Verify each test fails before implementing; commit after each task or logical group once the gates pass; stage specific files.
- Built-in themes are immutable from the moment T052 authors them (pinned hashes); later tasks only add tests, never edit `@1`.

## Phase 10: Convergence

- [X] T093 CRITICAL: Give every diagnostic code owned by this feature a working example in the generated errors reference page (a minimal triggering document and its diagnostic), sourced from one shared set of trigger documents that `tests/error_catalogue.rs` also executes, and extend `tests/doc_coverage.rs` to fail when an owned code lacks one; reserved codes stay marked reserved per Constitution VIII / INV-Q5 (partial)
- [X] T094 Run `cargo audit` (not installed or run so far) after the lockfile change that added `serde_json` to `xtask`, and fix or document findings per AGENTS.md quality gates (missing)
- [ ] T095 Confirm the pushed branch is green in CI, in particular the new `cargo xtask schemas && git diff --exit-code schemas/` step and the website job, and fix any failure per INV-C1 / INV-Q2 (partial)
- [X] T096 Update `examples/README.md`, which still says each example "should have a matching snapshot test", to describe the conformance harness that actually runs them, per Constitution VIII "docs describe only what exists" (partial)
- [X] T097 Resolve the unused `insta` dev-dependency in `crates/boxscape-core/Cargo.toml`: use it for a snapshot test of the JSON validation report or remove it, per AGENTS.md "no speculative dependencies" (unrequested)
- [X] T098 Record in `plan.md` (or `research.md`) that version handling lives in the reader rather than `validate/version.rs` as T078 names it, so the artifacts match the code per FR-006 (partial)
