---

description: "Task list for shipped agent skills (007)"
---

# Tasks: Shipped Agent Skills

**Input**: [spec.md](./spec.md), [plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Method**: Test-first (constitution IV). Every behavior task is preceded by its failing test; write the test, run it, see it fail for the right reason, then implement. Tests named below are those the task introduces. `[P]` = different files, no dependency on an incomplete task. Commit after each task or small group once fmt, clippy, test and doc pass (plus `cargo xtask docs` drift and the website build when touched). Paths are relative to the repo root. `data-model.md` constrained fields are cited as `data-model.md` `Entity.field`.

Quality gates (referred to as "gates"): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace --all-features`, `cargo doc --workspace --no-deps`; and `cargo deny check` when dependencies change.

## Phase 1: Setup

- [x] T001 Create `skills/draw-diagram/SKILL.md` as a minimal valid skill (frontmatter `name: draw-diagram`, a one-sentence description with when-to-use, a heading) plus `skills/draw-diagram/examples/hello.boxscape.yaml` copied canonical from `examples/basic/three-boxes.boxscape.yaml` with the metadata header from `contracts/skill-format.md` rule 6
- [x] T002 Add `sha2 = "0.10"` to `crates/boxscape-core/Cargo.toml` (research R4); run `cargo deny check` and `cargo audit`; note the justification in the commit message
- [x] T003 Create `crates/boxscape-core/build.rs` that walks `../../skills` in sorted order and writes `$OUT_DIR/skills_embedded.rs` (a `static EMBEDDED: &[(&str, &[u8])]` of forward-slash paths with `include_bytes!`), emits `cargo:rerun-if-changed` for the directory and every file, fails the build with `cargo::error=` on a non-UTF-8 name or a path outside `[A-Za-z0-9._/-]`; no `unwrap`/`expect` (research R3)

---

## Phase 2: Foundational (blocks all stories)

**Purpose**: the pure `skills` module, its error type, and the content-check engine every later task relies on.

- [x] T004 [P] Write failing tests in `crates/boxscape-core/tests/skills_model.rs`: `SkillName` accepts `draw-diagram`, rejects `Draw`, `a_b`, empty, 65 chars (`data-model.md` `SkillName.name`); `SkillPath` rejects `..`, leading `/`, `\`, empty and `.` segments, non-ASCII (`data-model.md` `SkillFile.path`); digest of `b"abc"` equals the known SHA-256 as `sha256:ba7816bf…`
- [x] T005 Implement `crates/boxscape-core/src/skills/{mod.rs,digest.rs}` and `pub mod skills;` in `crates/boxscape-core/src/lib.rs`: `SkillName`, `SkillPath` newtypes, `Sha256Digest`, `SkillFile` (incl. `media_type` per `data-model.md` `SkillFile.media_type`), `Skill`, `skills::list()`, `skills::get(name)`, `skills::file(name, path)`; shipped order = `draw-diagram` first then alphabetical; `include!` the generated table; make T004 pass
- [x] T006 [P] Write failing tests in `crates/boxscape-core/tests/skills_model.rs` for frontmatter: parses `name`, `description`, optional `metadata` map via `crate::yaml`; rejects missing `---`, unknown top-level keys, `allowed-tools`, description over 1024 chars (`data-model.md` `Skill.description`), name differing from folder
- [x] T007 Implement `crates/boxscape-core/src/skills/frontmatter.rs` (research R5) and wire into `Skill` construction; make T006 pass
- [x] T008 [P] Write failing tests in `crates/boxscape-core/tests/skills_errors.rs`: each `skills.*` code in `contracts/errors.md` is constructible, has message and hint, exit class (2/3/4), and appears in `contracts/errors.md`'s table (parse the table like `error_catalog.rs` does)
- [x] T009 Implement `crates/boxscape-core/src/skills/error.rs` (`SkillsError` via `thiserror`, `code()`, `hint()`, `exit_class()`, JSON envelope per `contracts/errors.md`); make T008 pass
- [x] T010 [P] Write failing INV-K2 tests in `crates/boxscape-core/tests/skills_content.rs`: every shipped skill valid (name equals folder, `SKILL.md` under 500 lines, at most 512 files (`data-model.md` `Skill.files`), under 512 KiB, no path equal ignoring case, no file named `.boxscape-skill.json`)
- [x] T011 Implement the validity checks as `crates/boxscape-core/src/skills/check.rs::validate_shipped()` returning a list of `(skill, path, line, message)`; make T010 pass
- [x] T012 [P] Write failing tests for the fence scanner in `crates/boxscape-core/tests/skills_content.rs`: finds fences with language and `key=value` info tokens (`expect=a.b,c.d`, `tool=x`), ignores indented fences, treats a `~~~` fence as a content-check error (skills use only backtick fences), reports 1-based line numbers, handles unterminated fences as an error
- [x] T013 Implement `crates/boxscape-core/src/skills/check.rs::fences(text)` and `diagram_blocks()` (INV-K3, research R8); make T012 pass
- [x] T014 [P] Write failing INV-K3 tests in `crates/boxscape-core/tests/skills_content.rs`: every diagram block and every `examples/*.boxscape.yaml` resolves with zero diagnostics and is canonical, or produces exactly its `expect` codes (add a fixture skill under `crates/boxscape-core/tests/fixtures/skills/` to prove the failing path: an unmarked warning, a wrong `expect`, a non-canonical file)
- [x] T015 Implement `check.rs::check_diagrams()` using the existing parse, validate, `geom::resolve` and canonical APIs (read how `crates/boxscape-core/tests/conformance.rs` does it); make T014 pass; run the gates and commit "feat: skills module, validity and diagram checks (T001-T015)"

**Checkpoint**: `boxscape_core::skills` lists and serves the one embedded skill; content checks run in `cargo test`.

---

## Phase 3: User Story 1 - An agent learns from the tool alone (P1) 🎯 MVP

**Goal**: list and read skills through the CLI and MCP (extension plus fallback tool), identical content.

**Independent test**: with only the binary or MCP server, list, read `draw-diagram`, copy its example, validate and render it (quickstart sections 1 and 2).

### Tests (write first, see them fail)

- [x] T016 [P] [US1] CLI tests in `crates/boxscape-cli/tests/skills.rs` (`assert_cmd`, `insta` for JSON): `skills list` text and `--format json` (`contracts/cli.md`); `skills show draw-diagram` bytes equal the embedded file and stdout has nothing else (INV-I1); `show … --files` text and JSON; `show nope` exits 3 with `skills.not_found` and valid names in the hint; `show draw-diagram/nope.md` exits 3 `skills.file_not_found`; `show draw-diagram/../x`, `/etc/passwd`, `a\b` exit 3 `skills.path_escape`; `render --help` and `--help` end with the skills pointer
- [x] T017 [P] [US1] MCP walking-skeleton test in `crates/boxscape-mcp/tests/skills.rs` using the scripted-client pattern from `crates/boxscape-mcp/tests/render.rs`: capabilities contain `resources` and `extensions["io.modelcontextprotocol/skills"]={"directoryRead":true}`; `skills/list` result matches `contracts/mcp.md` (`resultType`, `ttlMs`, `cacheScope`, `resources` with `sha256:` digests and sizes), for a `2025-11-25` client that sends no `_meta` and for a client that sends the `2026-07-28` `_meta` keys; `skills/get` by URI; `skills/get` unknown URI is `-32602`; `resources/read` bytes equal the core file; `resources/directory/read` on `skill://draw-diagram` and `…/examples`, unknown or file URI is `-32602`; `resources/list` lists every file; nothing but protocol bytes on stdout (INV-I2). If a rmcp behavior contradicts research R1, STOP and amend `research.md` and `plan.md` first
- [x] T018 [P] [US1] MCP tool tests in the same file: `get_skill` with no args lists, with `name` returns `SKILL.md`, with `name`+`path` returns the file, `path` alone errors, traversal errors with `skills.path_escape`; structured content equals CLI JSON (INV-C5, INV-K1); tool annotations are read-only (INV-I6); server `instructions` mentions `draw-diagram`, `get_skill`, `skill://` and stays under 600 chars
- [x] T019 [P] [US1] Parity test in `crates/boxscape-mcp/tests/skills.rs`: the CLI prints the `boxscape_core::skills` output builders verbatim, so compare the MCP stdio responses (real `boxscape-mcp` binary via `CARGO_BIN_EXE_boxscape-mcp`) with those builders, and add one CLI test per output shape asserting stdout equals the builder output: for every skill file, CLI `show --format json` content and digest equal MCP `resources/read` text and `skills/get` digest (INV-K1)

### Implementation

- [x] T020 [US1] Add serializable output types and builders in `crates/boxscape-core/src/skills/mod.rs` for the list, show, files and error envelopes of `contracts/cli.md` (`schema_version "1"`, `BTreeMap`/ordered output); unit tests beside them
- [x] T021 [US1] Implement `crates/boxscape-cli/src/skills.rs` and register `Command::Skills` in `crates/boxscape-cli/src/main.rs`: `list` and `show` (+ `--files`, `--format`), structured errors on stdout in JSON mode and `error[code]`/`hint:` on stderr in text mode, exit codes 3/2/4 per `contracts/errors.md`; LLM-written `--help` with example and failure modes; append the skills pointer to the top-level and `render` help; make T016 pass
- [x] T022 [US1] Implement `crates/boxscape-mcp/src/skills.rs`: extension capability (`enable_resources`, `enable_extensions_with`), `on_custom_request` routing for `skills/list`, `skills/get`, `resources/directory/read` (others fall through to `METHOD_NOT_FOUND`), `list_resources`, `read_resource`, `-32602`/`-32603` mapping, `ttlMs` 86400000 and `cacheScope` `"public"` (verify the allowed set against the base spec; record in `contracts/mcp.md` if different), SKILL.md resource `name`/`description`/`mimeType`, skill `_meta` tool-version key; make T017 pass; add a source-level test asserting `crates/boxscape-mcp/src/skills.rs` and `crates/boxscape-core/src/skills/` contain no `std::fs`, `std::net`, `std::process` or `println!` (FR-026, INV-I2)
- [x] T023 [US1] Implement tool `get_skill` and the server `instructions` in `crates/boxscape-mcp/src/main.rs` (+ `skills.rs`), description and example per `contracts/mcp.md` (INV-I6); make T018 and T019 pass
- [x] T024 [US1] Write the real `skills/draw-diagram/SKILL.md` first version (workflow loop with "render and look at the PNG", format primer, quoting and id rules, at least two complete examples, pointer commands for `boxscape skills show/examples`, links to the five specialists as planned placeholders removed until each exists) and `references/` files; keep examples as files with metadata; all checks of T010 to T015 stay green. (Full content pass is Phase 7; this is the MVP version.)
- [x] T025 [US1] Run the gates; run quickstart sections 1 and 2 by hand and record results in the commit message; commit "feat: skills list/show over CLI and MCP (T016-T025)"

**Checkpoint**: US1 deliverable and demonstrable.

---

## Phase 4: User Story 2b - Find a worked example (P2)

**Goal**: `find_example` and `boxscape skills examples` with identical deterministic results.

**Independent test**: query "decision diamond yes no" and get the matching example first in CLI and MCP.

- [x] T026 [P] [US2b] Failing unit and property tests in `crates/boxscape-core/tests/skills_examples.rs`: metadata header parse (`title`, `description`, `tags`, `expect`) with errors for missing fields, duplicate titles, empty description, uppercase or over-8 tags (`data-model.md` `Example.title`, `Example.description`, `Example.tags`, `Example.expect`); ranking per research R7 (tag 5, title 3, file name 2, skill name 2, description 1, plural fold); ties by skill then path; limit default 5 and max 20; empty result carries a hint listing tags; proptest: same query twice gives identical output and order is independent of query token order; every shipped example found by its own title at rank 1 (INV-K7)
- [x] T027 [US2b] Implement `crates/boxscape-core/src/skills/examples.rs` (index built lazily with `std::sync::OnceLock`, `find(query, FindOptions)`, `ExampleMatch`), validate `query` length 1 to 200 and `limit` 1 to 20 with `skills.example_query`; make T026 pass
- [x] T028 [P] [US2b] Failing CLI tests in `crates/boxscape-cli/tests/skills.rs` for `skills examples` (`--skill`, `--tag`, `--limit`, `--content`, text and JSON per `contracts/cli.md`, no-match exit 0 with hint, bad `--limit` exit 2) and MCP tests in `crates/boxscape-mcp/tests/skills.rs` for `find_example` (schema, `additionalProperties: false`, annotations, content only with `include_content`), plus CLI/MCP JSON equality (INV-C5, INV-K7)
- [x] T029 [US2b] Implement `skills examples` in `crates/boxscape-cli/src/skills.rs` and `find_example` in `crates/boxscape-mcp/src/skills.rs`; make T028 pass
- [x] T030 [US2b] Add metadata headers to every existing example file; add two more `draw-diagram` examples (two-box connector, small card layout) so the index is non-trivial; run the gates and commit "feat: example search (T026-T030)"

---

## Phase 5: User Story 4 - Skills cannot silently go stale (P2)

**Goal**: staleness is a test failure, with generated regions and docs checks.

**Independent test**: quickstart section 4: each of the three breakages fails a test with a clear message.

- [x] T031 [P] [US4] Failing tests in `crates/boxscape-core/tests/skills_content.rs` for INV-K4 and K8 using fixture skills in `crates/boxscape-core/tests/fixtures/skills/`: a cited code that does not exist (message names skill, line, code); a code span with a non-group prefix is ignored; a broken relative link; a cross-skill link that resolves; a specialist missing `## Gotchas`; a gotcha without a **Cite** line; a cited code with no `expect` demonstration in the entry; an entry with no clean avoidance example (diagram block without `expect` or link to a clean example); en-US spelling violation inside `skills/` (reuse `OLD_SPELLINGS` from `crates/boxscape-core/src/spelling.rs`)
- [x] T032 [US4] Implement in `check.rs`: `check_codes()` (groups derived from `diag::code::ALL`), `check_links()`, `check_gotchas()` (contracts/skill-format rule 11), and extend `crates/boxscape-core/tests/spelling.rs` to scan `skills/`; make T031 pass and wire all checks into the real `skills_content.rs` over the shipped set
- [x] T033 [P] [US4] Failing CLI test in `crates/boxscape-cli/tests/skills_docs.rs`: every ` ```sh ` line starting `boxscape ` in every shipped skill, run through the real binary with `--help` appended, exits 0 (research R8), and a fixture line with an unknown flag or subcommand fails; failing MCP test in `crates/boxscape-mcp/tests/skills_docs.rs`: every ` ```json tool=<name> ` block passes the flat-schema argument check against `tools/list` from the real binary, and unknown tool names, unknown keys and wrong types fail
- [x] T034 [US4] Implement the two test harnesses: a shared extractor in `crates/boxscape-core/src/skills/check.rs` for `sh` command lines and `tool=` blocks from every shipped skill, reused by both crates' tests, plus the binary-driven checks in each crate's test; no new dependencies and no lib target; make T033 pass
- [x] T035 [P] [US4] Failing drift test in `crates/boxscape-core/tests/skills_content.rs`: each `<!-- boxscape:generated NAME -->` region (names in `contracts/skill-format.md` rule 12) equals `check::generate(NAME)`; unknown or unterminated region fails; add `theme-tokens`, `hue-classes`, `limits`, `error-codes`, `element-types` generators in `crates/boxscape-core/src/skills/generated.rs` using `theme::token_listing`, the hue list, `Limits`, `diag::code::ALL`
- [x] T036 [US4] Implement `generated.rs` and extend `crates/xtask/src/docs.rs` so `cargo xtask docs` rewrites the regions in `skills/**`; add the regions (`hue-classes`, `theme-tokens`) to `skills/draw-diagram/references/format-primer.md`; make T035 pass; update `.github/workflows/ci.yml` so the drift check is `git diff --exit-code schemas/ website/ skills/`
- [x] T037 [P] [US4] Update `.agents/skills/boxscape-format/SKILL.md` per research R10 (pointer, "When you change the format" extended with "update the affected shipped skills (Principle IX)", BLESS workflow, diagnostics list) and add a test in `crates/boxscape-core/tests/skills_content.rs` that it stays under 40 lines and contains `boxscape skills show draw-diagram`; confirm the mapping table in plan.md "Content plan" covers all 14 rules before deleting them
- [x] T038 [US4] Update `AGENTS.md` (the `CLAUDE.md` symlink target) Documentation-is-Part-of-Done and Project Skills table: shipped skills in `skills/`, "update affected skills in the same change", `boxscape-format` now a pointer; run the gates and commit "feat: skills content checks, generated regions, drift (T031-T038)"

---

## Phase 6: User Story 3 - Install skills into agent hosts (P2)

**Goal**: `skills install` and `skills export` with safe, idempotent, atomic behavior.

**Independent test**: quickstart section 3.

- [x] T039 [P] [US3] Failing unit and property tests in `crates/boxscape-core/tests/skills_install.rs` for the pure planner (research R6, `data-model.md` `InstallMarker`, `TargetState`, `InstallPlan`): Absent gives Create; pristine and equal gives Unchanged; pristine and older gives Update with removals of files no longer shipped; no marker gives Refuse(unmanaged); edited, extra or missing file gives Refuse(modified); marker for another skill or unparsable gives Refuse(bad_marker); symlink gives Refuse(symlink) even with force; `force` turns the first four into Update but never symlink; marker bytes are stable (sorted keys, trailing newline, no timestamp); proptest: planning is idempotent (apply plan, replan gives all Unchanged) and never produces a write path outside `<skill>/<shipped path>` or the marker
- [x] T040 [US3] Implement `crates/boxscape-core/src/skills/install.rs` (marker type, `plan`, pristine detection, export variant with no marker); make T039 pass
- [x] T041 [P] [US3] Failing CLI tests in `crates/boxscape-cli/tests/skills_install.rs` using temp dirs: `--claude <dir>` writes `<dir>/.claude/skills/<name>/…` with marker, creating `.claude/skills` when `<dir>` exists but `.claude` does not, and failing `skills.io` with a hint when `<dir>` itself does not exist; a stale `.<name>.boxscape-tmp` or backup folder from an interrupted run is removed and never counts as unmanaged; `--agents <dir>` writes `.agents/skills`; `--user --host claude` with `HOME` set to a temp dir writes `$HOME/.claude/skills`; `--host agents`; `--user` alone exits 2 `skills.host_required`; no target or two targets exit 2 `skills.target_required`; missing `HOME` exits 4 `skills.home_unknown`; second run all `unchanged` with zero file modification times changed; edit a file then install exits 3 `skills.modified` for that skill only while others proceed; unmanaged same-name folder exits 3 `skills.unmanaged`; `--force` replaces; `--dry-run` writes nothing and reports the same actions; `--skill` filter; JSON per `contracts/cli.md`; symlinked skill folder exits 3 `skills.path_escape` and a symlinked root named by the user is followed; `export` writes no marker, refuses a non-empty skill folder (`skills.not_empty`) without `--force`; a failure injected mid-install (read-only subdirectory on Unix) leaves the previous folder intact and no temp folder behind (`skills.io`)
- [x] T042 [US3] Implement the effect layer in `crates/boxscape-cli/src/skills.rs`: resolve roots (R11), read `TargetState` with `symlink_metadata`, execute plans via temp-dir-then-rename with the backup sequence for replacing an existing folder (R6 step 3), remove stale temp and backup folders left by an interrupted run before planning, clean temp and backup folders on failure, create `<root>/.claude/skills` (or `.agents/skills`) with `create_dir_all` only below the existing user-named directory and refuse symlinked components below it, `--dry-run`, JSON and text output, exit codes; Windows-specific code paths behind `cfg` with a unit test of the sequence using an injectable filesystem trait; make T041 pass
- [x] T043 [US3] Add `crates/boxscape-cli` help text with examples and failure modes for `install` and `export`; run the gates; commit "feat: skills install and export (T039-T043)"

---

## Phase 7: User Story 2 - Skills prevent layout mistakes (P1, content)

**Goal**: the full content set. Each task authors one skill with its examples and gotchas, keeping all checks green, then an adversarial pass. Content comes from observed behavior: render the examples (`boxscape render`) and look at them; every layout claim must be demonstrated by an example.

**Independent test**: for each gotcha, an `expect=` example produces its code and the avoidance example produces none (INV-K3, K8); trials in Phase 9.

- [x] T044 [US2] Complete `skills/draw-diagram/SKILL.md` and `references/{workflow,format-primer,layout,gotchas}.md`: covers developer-skill rules 0 to 6, 10, 12, canonical form and core layout (grid, `"50%"` centering, spacing scale, default box sizes, leaving room for connector text, aligning, sizing), top gotchas, links to specialists; 3 examples plus layout-lesson examples; every rule from `.agents/skills/boxscape-format` mapped per plan "Content plan"
- [x] T045 [P] [US2] Author `skills/draw-flowchart/` (SKILL.md under 500 lines, `references/`, 6 examples including decision, loop with `via`, label room, parallel exits) and its Gotchas (`route.marker_clearance`, `route.crosses_element`, `route.overlap`, `layout.text_overflow`) each with an `expect=` demonstration and an avoidance example
- [x] T046 [P] [US2] Author `skills/draw-swimlane-diagram/` (5 examples; rules from developer-skill #11; lane sizing for the tallest step, fixed columns, handoffs) with Gotchas (`layout.overflow`, `route.crosses_element`, `route.overlap`, a "No diagnostic" ragged-columns entry)
- [x] T047 [P] [US2] Author `skills/draw-architecture-diagram/` (5 examples: tiers, nested groups, fit containers, tinted groups, cross-boundary connectors) with Gotchas (`layout.cycle`, `layout.overflow`, `route.crosses_element`, `ref.unknown_class`)
- [x] T048 [P] [US2] Author `skills/route-diagram-connectors/` (8 examples; developer-skill rules 7 to 9; anchors and fractions, even spacing, `via`, `stub`, `segments`, markers, jumps, labels, rounded bends) with Gotchas (`route.marker_clearance`, `route.overlap`, `route.crosses_element`, `anchor.coincident`, `anchor.fraction_range`, `route.bad_segment`)
- [x] T049 [P] [US2] Author `skills/fit-diagram-text/` (7 examples; developer-skill rules 13 and 14; `fit|fill|auto`, wrapping, zones, the lone-corner gap, badges, `text.gap`, `muted`/`small`) with Gotchas (`layout.text_overflow`, `layout.badge_overlap`, `layout.overflow`, `text.font_substituted`)
- [x] T050 [US2] Update `draw-diagram` links to the now-existing specialists and mention `find_example`/`skills examples`; run `boxscape render` on every example and review the PNGs for layout quality (record any rendering surprises as new gotchas); run all content checks
- [x] T051 [US2] Run the `adversarial-review` skill on `skills/` (facts versus `website/src/content/docs/format/`, planned features presented as real, un-demonstrated layout claims, gotchas that do not reproduce); fix findings; run the gates; commit one commit per skill plus "docs: adversarial review of skills (T044-T051)"

---

## Phase 8: User Story 5 - One source of authoring knowledge (P3)

**Goal**: no duplicated authoring rules.

- [x] T052 [US5] Verify with a grep-based checklist in `specs/007-agent-skills/migration.md` that every one of the 14 developer-skill rules appears in a shipped skill (file and heading cited), and that `.agents/skills/boxscape-format/SKILL.md` holds only the pointer and contributor-only parts (T037 test passes); commit "docs: skills migration record (T052)"

---

## Phase 9: Polish and cross-cutting

- [x] T053b Website `Example` component (`website/src/components/Example.astro`) shows the test-written PNG above the YAML for every documented example (FR-028b); all hand-written format pages use it; `npm run build` passes
- [x] T053a Best-practice examples (FR-028a): rewrite non-geometry `examples/` files (basic, connectors, containers, layout, shapes, styling, themed, themes) and the website pages that embed them (`placing-elements.mdx`, generated `reference/examples.md` and `errors.md` via `cargo xtask docs`) to be minimal and layout-first, dropping explicit `anchor: [start, start]`, `at` and `size` unless the example is about them; keep `examples/geometry/` hand-derived fixtures unchanged; regenerate snapshots and review each diff; commit separately (done: anchors removed mechanically where `at`/`size` were numeric; layout-first rewrites of basic, themes and nested-cards; the remaining `anchor` uses are in examples about relative placement, text wrapping and the exhaustive property catalog)
- [x] T053 [P] Documentation (Principle VIII and IX, constitution workflow): `README.md` skills section (what, commands, MCP, install targets); `website/src/content/docs/skills/index.mdx` guide (what skills are, how agents use them, install recipes per host, writing and maintaining skills from `contracts/skill-format.md`); extend `crates/xtask/src/docs.rs` to generate the `skills` CLI reference, the skills error-code page from `contracts/errors.md`, and a skills/examples catalog page from `boxscape_core::skills`; update `examples/README.md` (skills own their examples; where they are tested); add website sidebar entry; run `cargo xtask docs` and `cd website && npm run build`
- [x] T054 [P] Skills task per constitution: confirm every skill mentions current CLI/MCP behavior (no `(planned)` features presented as real); confirm `draw-diagram` documents `skills install` and `find_example`; this feature's own skills-update obligation is the content of T044 to T050
- [x] T055 [P] Performance and size tests: in `crates/boxscape-core/tests/skills_perf.rs` (`#[ignore]`, run in the CI release perf step beside `perf` and `geom_perf`, so add it to that CI line) assert `list`, `get`, first and repeated `find` under 50 ms on the embedded set and the install planner for all skills under 200 ms; in `skills_content.rs` assert total embedded content under 400 KiB (content size only; binary size is not asserted, it is flaky)
- [x] T056 [P] Security review: run the `security-review` skill over install and export (path handling, symlinks, temp files, Windows rename, `HOME` handling) and over the MCP URI handling (traversal, oversized params); add regression tests for each finding first
- [ ] T057 Write `specs/007-agent-skills/trials.md` (five prompts, one per specialist, measurement method; at least 5 runs per specialist with and without skills) and run the trials, recording first-render errors and warnings (SC-002); feed any new gotchas back into the skills (T044 to T049) with demonstrations (method and prompts written in trials.md; runs need fresh agents and are not yet performed)
- [x] T058 Run the full quality gates (`fmt`, `clippy`, `test`, `doc`, `cargo deny check`, `cargo audit`, `cargo xtask schemas && cargo xtask docs && git diff --exit-code schemas/ website/ skills/`, website build), grep docs for renamed or removed names, and run quickstart sections 1 to 5; report actual results (ran fmt, clippy, test, doc, cargo deny, schema and docs drift, website build and quickstart 1, 3; `cargo audit` is not installed here)
- [x] T059 Final `adversarial-review` of the whole change; fix; update `specs/007-agent-skills/spec.md` Status to Implemented; commit "chore: finish 007 agent skills (T052-T059)"

---

## Dependencies and order

- Phase 1 then Phase 2 (blocking). US1 (Phase 3) needs Phase 2. Phase 4 (find example) needs US1's CLI and MCP scaffolding. Phase 5 (staleness) needs Phase 2 checks and benefits from Phase 4's example metadata. Phase 6 (install) needs Phase 2 only and can run in parallel with Phases 4 and 5 by a second worker. Phase 7 (content) needs Phases 3, 4 and 5 (checks must exist before content is written). Phase 8 and 9 last.
- Within a phase: tests before implementation; `[P]` tasks touch different files.
- Parallel examples: T004, T006, T008, T010, T012, T014 (distinct test sections, merge carefully if they share a file); T016 to T019; T045 to T049 (five skills, separate folders); T053 to T056.

## Implementation strategy

1. MVP = Phases 1 to 3: skills served over CLI and MCP with a first `draw-diagram`.
2. Add example search (4) and the staleness machinery (5) before writing the bulk content, so content authoring is test-driven.
3. Install (6) is independent and can ship separately.
4. Content (7) is the product: do it with rendered PNG review and adversarial review, then trials (T057).

## Notes

- Constrained fields cited: `SkillName.name` (T004), `SkillFile.path` (T004, T010), `SkillFile.media_type` (T005), `Skill.description` (T006), `Skill.files` (T010), `Example.title`, `Example.description`, `Example.tags`, `Example.expect` (T026), `InstallMarker`, `TargetState`, `InstallPlan` (T039).
- Each commit message carries the task IDs and the attribution line from the session instructions.
