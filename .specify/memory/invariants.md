# boxscape Invariants

Invariants are guarantees that must **always** hold. Each has a stable ID, and each must be enforced by a named kind of test or tooling check. Specs and plans reference invariants by ID (e.g. "preserves INV-D2"). Changing or removing one is a constitution-level amendment.

Legend for **Enforced by**: `unit`, `prop` (proptest), `snap` (insta), `cli` (assert_cmd), `mcp` (protocol test), `lint` (clippy/deny/CI), `ci` (CI script).

## D — Determinism & Purity

| ID | Invariant | Enforced by |
|---|---|---|
| INV-D1 | Same input + options ⇒ byte-identical output (all formats), across runs and platforms. | snap, prop |
| INV-D2 | Core crate performs no I/O, reads no clock/env/RNG, and uses no network. Auto-generated IDs are content-derived. | lint (no-std-io deny list), ci |
| INV-D3 | Output never depends on hash-map iteration order or thread scheduling. | prop |

## M — Model & Format

| ID | Invariant | Enforced by |
|---|---|---|
| INV-M1 | `parse(serialize(d)) == d` for every valid diagram `d` (lossless round-trip). | prop |
| INV-M2 | A diagram that passes validation can always be rendered; rendering never fails for validity reasons. | prop |
| INV-M3 | Every diagram has a `version` field; unknown major versions are rejected with a structured error. | unit |
| INV-M4 | Element IDs are unique within a diagram; edges reference only existing elements. | prop |
| INV-M5 | Auto-layout never overlaps sibling elements and never produces NaN/∞ coordinates. Explicitly positioned overlap is permitted and reported as a warning. | prop |

## C — Contracts & Compatibility

| ID | Invariant | Enforced by |
|---|---|---|
| INV-C1 | Committed JSON Schemas in `schemas/` match what the code generates (no drift). | ci |
| INV-C2 | Every error has a stable machine `code`, a `message`, and (where actionable) a `hint`; codes are never reused or silently renamed. | unit, snap |
| INV-C3 | JSON output includes `schema_version`; fields are only added in minor versions. | snap |
| INV-C4 | CLI exit codes are documented and stable: `0` ok, `1` internal error, `2` usage error, `3` invalid input/diagram, `4` I/O error, `5` limit exceeded. | cli |
| INV-C5 | CLI and MCP produce identical results for equivalent requests (parity). | cli, mcp |

## I — Interface Behaviour

| ID | Invariant | Enforced by |
|---|---|---|
| INV-I1 | stdout contains only the result payload; diagnostics/logs go to stderr. | cli |
| INV-I2 | MCP server never writes non-protocol bytes to stdout. | mcp |
| INV-I3 | No command prompts interactively or requires a TTY; colour only when explicitly requested. | cli |
| INV-I4 | Validation reports **all** problems in one pass, each with a location (path/ID). | unit, snap |
| INV-I5 | Every CLI command supports `--format json`; every MCP tool returns structured content plus a text fallback. | cli, mcp |
| INV-I6 | Every MCP tool has a description, input schema, and at least one example; tools are annotated read-only/destructive correctly. | mcp |

## S — Safety & Security

| ID | Invariant | Enforced by |
|---|---|---|
| INV-S1 | Resource limits are enforced and exceeding one yields a `limit.*` error, never a hang, OOM, or panic: bytes, depth, nodes, and edges, plus a deterministic work budget in the pure core (`limit.work`, standing in for time because the core has no clock) and wall-clock timeouts in the CLI/MCP frontends. | prop, unit |
| INV-S2 | Arbitrary bytes as input never cause a panic (fuzz-clean parser). | prop (+ cargo-fuzz) |
| INV-S3 | All user-supplied text is escaped in rendered output (SVG/HTML); no script or external-resource injection. | snap, unit |
| INV-S4 | File access is restricted to explicitly permitted paths; no traversal via `..` or symlinks escaping the root. | unit, mcp |
| INV-S5 | No `unsafe`, and no `unwrap`/`expect`/`panic!` in non-test code. | lint |

## K — Knowledge (shipped skills)

| ID | Invariant | Enforced by |
|---|---|---|
| INV-K1 | The CLI and MCP serve byte-identical content, digests and file lists for every skill file, from the single embedded source. | cli, mcp |
| INV-K2 | Every shipped skill is valid: frontmatter `name` equals its folder, `description` present, `SKILL.md` under 500 lines, at most 512 files and 512 KiB, all paths safe and unique ignoring case. | unit |
| INV-K3 | Every diagram in a skill (fence or example file) resolves with zero diagnostics and is canonical, unless it declares `expect=` / `# expect:`, in which case it produces exactly those codes. | unit, snap |
| INV-K4 | Every diagnostic code, CLI command and flag, and MCP tool argument a skill cites exists; every relative link and cross-skill link resolves. | unit, cli, mcp |
| INV-K5 | Generated skill regions equal what the code produces (no drift). | ci, unit |
| INV-K6 | Install writes only inside the chosen root and only boxscape-owned skill folders; never follows a symlink inside the root; never overwrites a non-pristine or unmanaged folder without `--force`; is idempotent; leaves no partial folder on failure. | unit, prop, cli |
| INV-K7 | `find_example` and `skills examples` return identical, deterministic results (score then skill then path); every example is findable by its own title at rank 1. | unit, cli, mcp |
| INV-K8 | Every specialist skill has a Gotchas section whose entries each cite a diagnostic code (or `No diagnostic`) and an avoidance; every cited code is demonstrated by an `expect` example. | unit |

## Q — Quality Gates

| ID | Invariant | Enforced by |
|---|---|---|
| INV-Q1 | `fmt`, `clippy -D warnings`, `test`, `doc`, `cargo deny` all pass on `main`. | ci |
| INV-Q2 | Website builds without errors and its generated reference matches the binary (`--help`, schemas, error codes). | ci |
| INV-Q3 | Every public item is documented. | lint |
| INV-Q4 | Docs match behaviour: every user-visible change updates README, website pages, and examples in the same change; documented examples are executed in tests so they cannot rot. | ci, review |
| INV-Q5 | Format documentation is exhaustive: every model property, enum value, value form, diagnostic code, built-in theme token, anchor, and algorithm has a reference entry and at least one example; a coverage test fails when the generated schema or code catalogue contains an item with no documentation entry. | ci |
