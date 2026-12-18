# boxscape Constitution

boxscape is a Rust CLI and MCP server for creating, validating, and rendering diagrams, built for AI agents as the primary users.

## Core Principles

### I. Agent-First Interfaces
Every interface (CLI, MCP, error messages, docs) is designed for an LLM caller first and a human second. Output is structured, stable, and self-describing; errors say what went wrong, where, and how to fix it. Human-friendly rendering is opt-in, never the default at the expense of machine readability.

### II. One Core, Thin Frontends
All diagram logic (model, parsing, validation, layout, rendering) lives in `boxscape-core`. The CLI and MCP server are adapters that translate I/O and nothing else. Any capability is available through both frontends; behaviour is never implemented twice.

### III. Deterministic and Pure by Default
The same input and options always produce byte-identical output. Core functions are pure: no clock, randomness, environment, network, or filesystem access. Effects live at the edges (CLI/MCP) and are explicit.

### IV. Test-First (NON-NEGOTIABLE)
Red → Green → Refactor. A failing test MUST precede every behaviour change and bug fix. Snapshot, property, CLI, and MCP-protocol tests back the contracts in the Invariants document. Snapshot updates are reviewed, never blanket-accepted.

**Spike exception.** Exploratory work to answer a question (feasibility, API shape, layout approach, crate evaluation) MAY skip test-first, provided all of the following hold:
- The spike lives on a branch named `spike/<topic>` and is never merged into `main`.
- It is time-boxed, with the box and the question stated up front (in the spec's research notes or the branch description).
- Its findings are recorded in the relevant spec or plan artifacts (e.g. `research.md`); the code is not the deliverable.
- Production code informed by a spike is written fresh, test-first, through the normal speckit workflow. Spike code MUST NOT be copied in wholesale.

Rationale: spikes exist to learn cheaply; test-first protects code that ships. Keeping spike code off `main` preserves the guarantee that everything merged was driven by tests.

### V. Contracts Are Versioned
The diagram input format, JSON output, error codes, CLI flags, and MCP tool schemas are public contracts. They are described by generated JSON Schema, carry a version, and change only through the compatibility rules below. Schemas are generated from code, never hand-maintained.

### VI. Untrusted Input, Bounded Resources
All diagram input is untrusted. Parsing, layout, and rendering enforce configurable limits (size, depth, node/edge count, time) and fail with a structured error rather than hang, crash, or exhaust memory. Output escapes all user-supplied text.

### VII. Simplicity and Evidence
Build only what a current spec requires (YAGNI). Every new dependency, crate, or abstraction is justified in the plan. Claims of "done" require the quality gates to have actually been run and passed.

### VIII. Exhaustive, Living Format Documentation
The diagram file format MUST be documented exhaustively: every element type, property, value form, enum value, theme selector and token, anchor, algorithm, diagnostic code, limit, and metadata field has a reference entry stating its meaning, defaults, constraints and errors, and at least one working example. The documentation is normative alongside the generated schema, and a format feature without documentation and examples is not shipped. Documentation and examples MUST be updated in the same change as any change to the format, and examples MUST be executed by the test suite (parsed, validated, and snapshot-checked) so they cannot drift. The reference is generated from the code and schema wherever possible; hand-written pages cover concepts and guides.

### IX. Shipped Skills Stay Current
Boxscape ships agent skills (Agent Skills format: `SKILL.md` plus `references/` and examples) embedded in the binary, so an agent can learn to use the tool from the tool. They are exposed through the CLI (`boxscape skills list|show|examples|install|export`) and through MCP (the `io.modelcontextprotocol/skills` extension: `skills/list`, `skills/get`, `skill://` resources), with `get_skill` and `find_example` tools as a fallback for clients without the extension. The two frontends MUST serve identical content from one source in `boxscape-core`.

- **Same-change updates.** Any change that adds, alters, or removes a format feature, CLI command or flag, MCP tool, or diagnostic code MUST update every affected skill in the same change.
- **Tested, not conventional.** Skills are verified by tests: every YAML example parses, validates, and is canonical (examples live in the skill's own folder, so a skill is self-contained when installed, and the skill tests execute them); every diagnostic code a skill cites exists; frontmatter, name-equals-directory, and size limits (including the MCP per-skill file and byte caps) hold; generated sections (token lists, code tables) have a drift check.
- **Only what exists.** Skills describe current behaviour only; planned work is labelled as such.
- **Shape.** A general `draw-diagram` skill covers the workflow (write, validate, render, inspect, fix), a format primer, and core layout guidance. Specialist skills cover deeper patterns with many examples. Every specialist has a Gotchas section whose entries are tied to diagnostic codes and say how to avoid the problem, not only how to fix it.
- **Naming.** Skill names are natural activity names (what a user asks for, such as `draw-flowchart`), so agents select them reliably.
- **Safe installation.** Installing skills writes only boxscape-owned directories, validates and resolves every path (INV-S4), and never overwrites unmanaged content without an explicit `--force`.

Rationale: skills are the interface through which agents learn the format; a stale skill produces confidently wrong diagrams, which is worse than none.

## Additional Constraints

- **Language/toolchain**: Rust stable, pinned in `rust-toolchain.toml`; `unsafe` is forbidden unless a ratified spec justifies it.
- **Panics**: No `unwrap`/`expect`/`panic!` in non-test code outside documented invariants.
- **MCP transport**: stdout is the protocol channel; all logging goes to stderr.
- **Website**: lives in `website/`, documents only what the tool actually does, and its CLI/schema reference is generated from the binary, not hand-written.
- **Licensing/deps**: `cargo deny` must pass; no copyleft dependencies in the core library without an approved exception.

## Development Workflow

- Features follow speckit: constitution → specify → clarify → plan → tasks → analyze → implement.
- Quality gates (`fmt`, `clippy -D warnings`, `test`, `doc`, schema-drift check, website build) must pass in CI before merge.
- Plans include a "Constitution Check" against these principles and `invariants.md`; violations need written justification in the plan's complexity table.
- **Documentation is part of "done" (Principle VIII).** Any change that adds, alters, or removes user-visible behaviour (commands, flags, MCP tools, formats, error codes, limits) MUST update `README.md`, the relevant `website/` pages, and examples in the same change. Every feature's `tasks.md` MUST include a documentation task, and `/speckit-analyze` flags its absence. Docs describe only what exists; planned work is labelled as such.
- **Skills are part of "done" (Principle IX).** Every feature's `tasks.md` MUST include a task to update the shipped skills (or state that none are affected), and `/speckit-analyze` flags its absence. New invariants for skills (INV-S*) are added to `invariants.md` during the spec/plan phase of the feature that introduces them.
- Changes to anything listed in `invariants.md` require updating that file and the tests that enforce it in the same change.

## Governance

This constitution supersedes other practices. Amendments need: a written rationale, an updated version, a review of dependent specs/plans/templates, and a migration note if a contract changes. Compatibility rules: while pre-1.0, breaking contract changes are allowed but must be versioned and noted in the changelog; from 1.0, breaking changes require a MAJOR bump and a deprecation period. `AGENTS.md` provides runtime guidance for agents; `.specify/memory/invariants.md` lists the testable guarantees.

**Version**: 0.5.2 | **Ratified**: 2026-12-17 | **Last Amended**: 2026-12-18
