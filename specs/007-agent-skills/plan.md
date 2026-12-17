# Implementation Plan: Shipped Agent Skills

**Branch**: `007-agent-skills` | **Date**: 2026-12-18 | **Spec**: [spec.md](./spec.md)

## Summary

Ship six agent skills (`draw-diagram`, `draw-flowchart`, `draw-swimlane-diagram`, `draw-architecture-diagram`, `route-diagram-connectors`, `fit-diagram-text`) embedded in the binary from a top-level `skills/` tree. A pure `boxscape_core::skills` module owns listing, file digests, example search, install planning and the content checks; the CLI adds `boxscape skills list|show|examples|export|install` and performs filesystem effects; the MCP server implements the `io.modelcontextprotocol/skills` extension (`skills/list`, `skills/get`, `resources/directory/read`, `skill://` resources) through `rmcp` 3.15 custom-request support, plus `get_skill` and `find_example` tools. Tests make staleness a build failure (Principle IX). See [research.md](./research.md) for decisions; the `rmcp` question (R1) is resolved by source reading, with a test-first walking skeleton as the first task.

## Technical Context

**Language/Version**: Rust 2024, stable pinned in `rust-toolchain.toml`; crate MSRVs unchanged (`boxscape-mcp` 1.88).
**Primary Dependencies**: existing (`serde`, `serde_json`, `schemars`, `indexmap`, `thiserror`, `clap`, `rmcp` 3.15, `tokio`). **New**: `sha2` 0.10 in `boxscape-core` (already in `Cargo.lock`; MIT OR Apache-2.0); justified in research R4. No markdown, embedding or search crates.
**Storage**: embedded static files; install writes the user's skills directory (CLI only).
**Testing**: unit, `proptest` (install planner, paths, ranking determinism), `insta` (JSON outputs), `assert_cmd` (CLI), scripted-client MCP tests, content tests (R8).
**Target Platform**: Linux, macOS, Windows (CI matrix); Windows rename semantics handled in install (R6).
**Project Type**: Rust workspace (core library, CLI, MCP, xtask) plus `skills/` content tree and website.
**Performance Goals**: `skills list/show/examples` under 50 ms (embedded, in-memory index); install of all skills under 200 ms on local disk. Binary growth under 600 KiB.
**Constraints**: core pure (INV-D2); stdout hygiene (INV-I1, I2); deterministic output (INV-D1); no network; `unwrap`-free; MCP limits 512 files / 16 MiB per skill.
**Scale/Scope**: 6 skills, about 40 files, about 30 examples, about 400 KiB of text.

## Constitution Check (v0.5.1)

| Principle | Status | How |
|---|---|---|
| I Agent-first | Pass | JSON on every command; stable `skills.*` error codes with hints; LLM-written help; skills themselves are agent-facing. |
| II One core, thin frontends | Pass | All content, listing, search, digests, planning in `boxscape-core::skills`; CLI and MCP only adapt I/O (CLI does filesystem effects; MCP maps JSON-RPC). |
| III Deterministic, pure | Pass | Embedded bytes, sorted tables, integer scores, no clock; planner is pure; effects only in the CLI. The marker has no timestamp. |
| IV Test-first | Pass | Task order puts each failing test before code; walking skeleton first; no spike branch needed (R1). |
| V Contracts versioned | Pass | `schema_version` on every JSON output; contracts in `contracts/`; extension revision pinned. |
| VI Untrusted input | Pass | Install paths validated; queries length-limited; skill files are trusted build inputs but validated at build/test time; hosts treat served skills as untrusted (our content avoids `allowed-tools` and scripts). |
| VII Simplicity | Pass | One new crate (`sha2`, already in the tree); no markdown/search dependency; no `--dest` flag; no images. |
| VIII Format docs | Pass | New behaviour documented (README, website guide, generated reference, errors page); skills teach but do not replace the format reference. |
| IX Shipped skills | Pass | This feature builds the mechanism; tasks include content, tests, and the doc and skills tasks. |

Invariants: preserves INV-D1..D3, I1..I6, C1..C5, S4, S5, Q1..Q5; adds INV-K1..K8 (already added to `.specify/memory/invariants.md`). INV-C5 is extended to skills (parity). INV-S4 covers install and export paths.

Post-design re-check: no new violations; Complexity Tracking empty.

## Project Structure

### Documentation (this feature)

```text
specs/007-agent-skills/
├── plan.md  research.md  data-model.md  quickstart.md  tasks.md (next)
├── contracts/ cli.md  mcp.md  errors.md  skill-format.md
├── checklists/requirements.md
└── trials.md            # written during implementation (SC-002)
```

### Source Code (repository root)

```text
skills/                                   # the shipped content (source of truth)
├── draw-diagram/            SKILL.md  references/{format-primer,layout,gotchas,workflow}.md  examples/*.boxscape.yaml
├── draw-flowchart/          SKILL.md  references/…  examples/…
├── draw-swimlane-diagram/   …
├── draw-architecture-diagram/ …
├── route-diagram-connectors/ …
└── fit-diagram-text/        …

crates/boxscape-core/
├── build.rs                              # embeds skills/ (R3)
├── src/skills/
│   ├── mod.rs                            # list, get, file, SkillName/SkillPath newtypes
│   ├── frontmatter.rs                    # parse via crate::yaml
│   ├── digest.rs                         # sha256 hex
│   ├── examples.rs                       # metadata parse, index, find (R7)
│   ├── install.rs                        # marker, TargetState, plan (pure) (R6)
│   ├── check.rs                          # content checks reused by tests and xtask (fences, links, codes)
│   └── error.rs                          # SkillsError with stable skills.* codes
└── tests/ skills_content.rs skills_install.rs skills_examples.rs skills_errors.rs

crates/boxscape-cli/
├── src/main.rs (+ src/skills.rs)         # `skills` subcommands, fs effects, JSON envelopes
└── tests/skills.rs skills_install.rs skills_docs.rs  # assert_cmd, insta, flags-in-skills check run through the real binary (`<args> --help`)

crates/boxscape-mcp/
├── src/lib.rs + src/skills.rs            # pure request handlers (method + params -> JSON or error code), INSTRUCTIONS const, tool input structs
├── src/main.rs                           # wires handlers into `on_custom_request`, `list_resources`, `read_resource`, `get_skill`, `find_example`
└── tests/skills.rs skills_docs.rs        # scripted stdio client (real binary), parity, tool-argument checks

crates/xtask/src/docs.rs                  # + generated skill regions, skills guide data, errors page rows
website/src/content/docs/skills/          # index.mdx (guide), generated reference pages
.agents/skills/boxscape-format/SKILL.md   # reduced to a pointer (R10)
specs/007-agent-skills/migration.md      # rule-by-rule migration record (T052)
README.md  examples/README.md  .specify/memory/invariants.md  .github/workflows/ci.yml (skills/ in drift check)
```

**Structure Decision**: Content at top level like `schemas/` and `examples/`; logic in core; adapters thin. CLI effects module separate so the planner stays pure.

## Content plan

Authoring rules map from the 14-rule developer skill (R10); each rule lands in exactly one place:

| Skill | Covers (from `boxscape-format` rule #) | Examples (min) | Gotchas (cite) |
|---|---|---|---|
| `draw-diagram` | workflow loop incl. looking at the PNG; header, block YAML, quoting, ids (1 to 4); element types (5); position, size, anchor, content box basics (6, 11 first half); styling and themes (0, 12); geometry all-or-nothing and reading diagnostics (10); canonical form; core layout: grid, alignment with `"50%"`, spacing scale, sizing defaults; links to specialists | 3 (hello, two-box connector, small card layout) | `value.cycle`, `ref.unknown_anchor`, `layout.cycle`, `schema.unknown_property`, no-grid drift (No diagnostic) |
| `draw-flowchart` | shapes for start/step/decision (diamond, rounded, cylinder), grid columns, branch labels and where they sit, loops and back edges with `via`, keeping one reading direction | 6 | `route.marker_clearance` (label room), `route.crosses_element`, `route.overlap` (parallel yes/no exits), `layout.text_overflow` (diamond text) |
| `draw-swimlane-diagram` | lane containers, shared width, header slot, steps at fixed columns with `y: "50%"`, lane height for tallest step, handoff connectors across lanes (11) | 5 | `layout.overflow` (lane too short), `route.crosses_element`, `route.overlap` (handoffs sharing a column), No diagnostic (ragged columns) |
| `draw-architecture-diagram` | containers `group|card|panel`, nesting and content box, tiers, `fit` containers, tinted groups with classes, cross-boundary connectors, legend-by-color | 5 | `layout.cycle` (fit container referencing itself), `layout.overflow`, `route.crosses_element` (connector through a tier), `ref.unknown_class` |
| `route-diagram-connectors` | anchors and fractions, even spacing of ends (7, 8), `route.style`, `via`, `stub`, `segments` (9), `exit/enter`, markers, jumps, labels, rounded bends, room for label text, avoiding crossings | 8 | `route.marker_clearance`, `route.overlap`, `route.crosses_element`, `anchor.coincident`, `anchor.fraction_range`, `route.bad_segment` |
| `fit-diagram-text` | `size: fit|fill|auto`, text wrapping, zones and the lone-corner extra gap (14), badges (13), `text.gap`, classes `muted` and `small`, overflow | 7 | `layout.text_overflow`, `layout.badge_overlap`, `layout.overflow`, `text.font_substituted` (No action), diamond/ellipse single-zone |

Example counts total about 34. Each example is also a layout lesson: its header comment states the grid, spacing and sizes chosen and why. Gotcha entries follow `contracts/skill-format.md` rule 11. The final authoring pass runs `adversarial-review` on every skill (facts against the format docs, no planned features presented as real).

## Implementation phases

(Each phase ends green on the gates; commit per task group; details become `tasks.md`.)

1. **Skeleton and embedding**: `skills/` with a minimal valid `draw-diagram`; `build.rs`; `skills` module (`list`, `get`, digests); K2 validity tests; walking-skeleton MCP test for capability, `skills/list`, `skills/get`, `resources/read`, errors (R1 check).
2. **CLI read side**: `list`, `show`, `--files`; errors and JSON; parity tests (K1).
3. **MCP full**: `resources/list`, `resources/directory/read`, `get_skill`, instructions; parity tests.
4. **Examples and search**: metadata parse, index, ranking, CLI `examples`, MCP `find_example`; K7 tests.
5. **Content checks**: fence scanner, diagram and example validation, code/links/flags/tools checks, gotcha structure (K3, K4, K8), spelling extension; generated regions and drift (K5) with `xtask docs`.
6. **Install and export**: planner (prop tests), CLI effects, atomic replace, Windows path handling, symlink refusal (K6).
7. **Content**: write the six skills and examples (draw-diagram, then specialists one commit each), migrate and shrink the developer skill, run adversarial review.
8. **Docs and polish**: README, website guide and reference, errors page, `examples/README.md`, CI drift check includes `skills/`, `trials.md`, constitution/analyze checks.

## Risks

- **Extension is Beta**: shapes may change; pinned revision, conformance test, contract note. (R2)
- **`rmcp` custom-request path**: first test proves it before building on it. (R1)
- **Content quality is the product**: trials (SC-002) and adversarial review; gotchas must be real, taken from observed mistakes and existing diagnostics.
- **Windows install semantics**: covered by the CI matrix; backup-and-rename sequence tested with injected failures in the planner executor.
- **Binary size**: asserted by a test (content under 512 KiB per skill).

## Complexity Tracking

None.
