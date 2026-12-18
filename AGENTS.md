# AGENTS.md — boxscape

boxscape is a Rust CLI **and** MCP server for creating, editing, and rendering diagrams. Its primary users are **AI agents**, not humans: every design decision favors machine-readable, deterministic, self-describing interfaces over pretty ones.

## Workflow: Spec-Driven (Speckit)

Use Speckit for new, independently scoped features. Do not jump straight to code for a new feature.

Treat user feedback, corrections and refinements on work already in progress as part of that work. Continue on the same branch and use the existing spec, plan and tasks. Update only the artifacts affected by the feedback before changing code. Start a separate Speckit flow only when the user requests one or asks for a distinct feature outside the active scope. Small fixes and chores may use the existing exception below.

1. `/speckit-constitution` — project principles (`.specify/memory/constitution.md`). The constitution is the source of truth; if it conflicts with this file, the constitution wins.
2. `/speckit-specify` — *what* and *why* only. No tech choices.
3. `/speckit-clarify` — resolve ambiguity before planning.
4. `/speckit-plan` — *how*: architecture, crates, data model, contracts.
5. `/speckit-tasks` — ordered, test-first task list.
6. `/speckit-analyze` — cross-check spec/plan/tasks for gaps before implementing.
7. `/speckit-implement` — execute tasks.

Rules:
- Specs live in `specs/NNN-feature-name/` (specs/ is empty until the first feature); never hand-edit generated numbering.
- Don't write production code for a feature that has no spec + plan + tasks, unless it's a small bug fix or chore.
- If implementation reveals the spec/plan is wrong, update the spec artifacts first, then the code.
- `.specify/` templates and scripts are tool-managed; don't edit them without being asked.

## Repository Layout

```
crates/boxscape-core   pure model, validation, geometry resolution (`geom/`), rendering (no I/O)
crates/boxscape-cli    `boxscape` binary, thin adapter
crates/boxscape-mcp    MCP server, thin adapter
crates/xtask           `cargo xtask schemas|docs` generators (repo automation, not published)
skills/                shipped agent skills (SKILL.md, references/, examples/), embedded in the binary and served by `boxscape skills` and the MCP skills extension
schemas/               generated JSON Schemas (never hand-edit; CI drift check)
examples/              sample diagrams shared by tests and docs (`geometry/`: hand-derived resolution fixtures)
website/               Astro Starlight docs site (npm; separate from Cargo)
specs/                 speckit feature specs
.specify/              speckit config, constitution.md, invariants.md
.agents/skills/        project skills (.claude/skills and CLAUDE.md are symlinks)
```

Governing documents: `.specify/memory/constitution.md` (principles) and `.specify/memory/invariants.md` (numbered, testable guarantees such as INV-D1). Cite invariant IDs in specs, plans, and tests; never weaken one without amending the constitution.

## Documentation Is Part of Done
- **The file format must be documented exhaustively, with examples (constitution Principle VIII, INV-Q5).** Every element, property, value form, enum value, token, anchor, algorithm, and diagnostic code needs a reference entry and a working example, updated in the same change. Examples live in `examples/`, are executed by tests, and feed the website.
- Any change to user-visible behavior (commands, flags, MCP tools, formats, error codes, limits) updates `README.md`, the relevant `website/` pages, and `examples/` **in the same change**. Not "later".
- Every feature's `tasks.md` includes a documentation task; a feature isn't complete without it.
- **Shipped skills stay current (constitution Principle IX, INV-K).** Any change to the format, CLI commands or flags, MCP tools, or diagnostic codes updates the affected skills in `skills/` in the same change, and every feature's `tasks.md` includes a skills task. The tests in `crates/boxscape-core/tests/skills_content.rs` fail on stale examples, unknown diagnostic codes and drifted generated regions (`cargo xtask docs` rewrites them). Examples in skills and docs are minimal and show best practice: rely on defaults and container layout, and set `at`, `size` or `anchor` only where the example is about them. Website examples show the rendered image beside the YAML (`<Example name="..." />`).
- Prefer generated reference (help text, schemas, error codes) over hand-written copies; hand-written pages cover concepts and guides.
- Documented examples must be exercised by tests so they can't rot (INV-Q4).
- Docs describe only what exists. Mark planned work explicitly as planned; remove docs for removed features.
- Before declaring done, grep the docs for names you renamed or removed.

## Website (`website/`)
- Astro Starlight; `cd website && npm ci && npm run build` must pass (INV-Q2).
- Document only behavior that exists. CLI/schema/error-code reference pages are generated from the binary, not hand-written.
- Website work doesn't touch Rust crates, and vice versa, except through generated artifacts.

## Architecture Principles

- **Core library + thin frontends.** Diagram model, validation, layout, and rendering live in a library crate (`boxscape-core`). The CLI and MCP server are thin adapters over the same core API — never duplicate logic between them. Prefer a Cargo workspace (`crates/core`, `crates/cli`, `crates/mcp`) once a second frontend exists.
- **CLI and MCP have feature parity.** Every capability is reachable from both; the MCP tool schema and CLI flags derive from the same definitions where possible.
- **Deterministic output.** Same input → byte-identical output. No timestamps, random IDs, or hash-map iteration order leaking into output (use `BTreeMap`/`IndexMap`, seeded or content-derived IDs).
- **Agent-first I/O.**
  - stdout = result only; stderr = logs/diagnostics. Never mix.
  - `--format json` available on every command; JSON output is a stable, versioned contract.
  - Errors are structured: stable error `code`, human `message`, and a `hint` telling the agent how to fix it. Exit codes are meaningful and documented.
  - Non-interactive by default: no prompts, no TTY assumptions, no color unless asked/TTY.
  - Validate before rendering; report *all* problems at once with locations (not first-error-only).
  - Self-describing: `--help` text and MCP tool descriptions are written for an LLM reader (when to use, inputs, examples, failure modes).
- **Diagram input is a text/data format** (agent-writable), with a JSON Schema published by the tool. Round-trip stability: parse → serialize → parse is lossless.
- **Stateless by default.** MCP tools take the diagram as input or a file path and return results; any server-side state must be explicit and documented.

## Rust Standards

- Edition 2024 (or latest stable), pinned via `rust-toolchain.toml`. MSRV documented in `Cargo.toml`.
- Library crates: `thiserror` for typed errors. Binary crates: `anyhow` allowed at the top level only, converted to structured errors at the boundary.
- **No `unwrap()`/`expect()`/`panic!`/indexing-that-can-panic in non-test code** except for proven invariants with a `// INVARIANT:` comment. Enforce with clippy lints in `Cargo.toml` (`[workspace.lints]`).
- `#![forbid(unsafe_code)]` unless a spec justifies otherwise.
- Make illegal states unrepresentable: newtypes for IDs, enums over stringly-typed fields, builders for complex construction.
- Public API: minimal surface, documented (`#![warn(missing_docs)]` on libs), `#[non_exhaustive]` on public enums/structs that will grow.
- Prefer `serde` + `schemars` for the data model so the JSON Schema is generated, not hand-written.
- Logging via `tracing`, to stderr only. MCP over stdio means **stdout is the protocol channel — never `println!` in server code paths.**
- Dependencies: add deliberately; prefer well-maintained crates, check licenses (`cargo deny`), keep the tree small. Justify new deps in the plan.
- Prefer MCP via the official Rust SDK (`rmcp`) unless the plan says otherwise.

## Spelling

- **All spelling is en-US**: code identifiers, comments, docs, commit messages, and format keywords (`center`, `color`, `gray`, `behavior`, `normalize`, `serialize`, `neighbor`). Never introduce British variants (`centre`, `colour`, `grey`, ...; the full list is `OLD_SPELLINGS` in `crates/boxscape-core/src/spelling.rs`, enforced by `tests/spelling.rs`), and do not accept them as aliases in the format, so the canonical form stays unique.

## Quality Gates (must pass before claiming "done")

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps          # warnings are errors in CI
```

Also run `cargo deny check` and `cargo audit` when dependencies change. Never report work complete without having actually run these and seen them pass; if a gate can't run, say so.

## Testing Policy (Test-First)

- Red → Green → Refactor (see the `red-green-refactor` skill). Write the failing test first; show it fail for the right reason.
- Bug fix = regression test first, then fix.
- **Spike exception** (constitution, Principle IV): exploratory work may skip test-first only on a `spike/<topic>` branch that is time-boxed, never merged to `main`, and records findings in the spec/plan (e.g. `research.md`). Production code is then written fresh and test-first; never copy spike code in wholesale. Don't invoke the exception for ordinary feature work or bug fixes.
- Layers: unit tests beside code; integration tests in `tests/`; **CLI tests** with `assert_cmd` + `predicates`; **snapshot tests** (`insta`) for rendered diagrams and JSON output; **property tests** (`proptest`) for parser/serializer round-trips and layout invariants; **MCP tests** driving the server over stdio with a scripted client.
- Golden/snapshot changes must be reviewed deliberately — never blanket-accept (`cargo insta accept`) without reading the diff.
- Tests must be deterministic and hermetic (no network, no wall-clock, no reliance on cwd).

## Evidence-Based Work

- Reproduce before fixing; verify after fixing. Report what you actually ran and saw.
- Don't guess at crate APIs — check docs (`cargo doc --open`, docs.rs) or source in `~/.cargo/registry` when unsure.
- Don't add speculative features, config, or abstractions beyond the current spec (YAGNI).
- When requirements are ambiguous, ask or run `/speckit-clarify`; don't silently pick.

## Git & Commits

- Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`). Small, focused commits.
- One feature branch per spec, named after the spec (`NNN-feature-name`).
- Never commit `target/`, secrets, or generated artifacts that can be rebuilt.
- **Commit regularly, but only when the codebase is stable**: after each completed task or coherent step, once the quality gates pass (fmt, clippy, test, doc; plus the website build if `website/` changed). Never commit a broken build or failing tests, and never use a commit to save work in progress. If a step can't reach green, fix it or stop and report; don't commit it.
- Run `git status` and review the diff before each commit; stage specific files, not blanket `git add -A`.
- Speckit flow: commit each artifact when it is settled (spec, plan, tasks), and each implemented task or small group of tasks, with the task ID in the message.
- Pushing, opening PRs, force-pushing, and rewriting history still require an explicit request.

## Project Skills (`.agents/skills/`)

| Skill | Use when |
|---|---|
| `speckit-*` | Spec-driven development workflow (see above) |
| `boxscape-format` | Pointer to the shipped skills (`boxscape skills show draw-diagram`), plus the "when you change the format" checklist; the authoring rules live in `skills/` |
| `rust-quality` | Writing/reviewing Rust; running the quality gates; setting up lints |
| `mcp-tool-design` | Adding or changing an MCP tool/resource/prompt |
| `agent-cli-design` | Adding or changing a CLI command, flag, output format, or error |
| `diagram-testing` | Adding tests for parsing, layout, rendering, CLI, or MCP |
| `red-green-refactor` (user-level) | Any behavior change |
| `adversarial-review` / `security-review` (user-level) | Before merging significant changes; anything handling file paths or untrusted input |

## Security

- Diagram input is **untrusted** (it may come from an LLM or a third party). Enforce size/depth/node-count limits, avoid unbounded recursion, and handle pathological layouts with timeouts or caps.
- File I/O: resolve and validate paths; no path traversal outside explicitly permitted roots; MCP file tools must be scoped.
- Rendered output (SVG etc.) must escape all user-supplied text; no script/foreign-content injection.
- No network access from the core library.
