# Research: Shipped Agent Skills

All unknowns from the plan's Technical Context, resolved. Sources: the MCP skills extension spec (`modelcontextprotocol/ext-skills`, `specification/beta/skills.mdx`, read in full), the `rmcp` 3.15.0 source in `~/.cargo/registry`, and this repository.

## R1. Can `rmcp` serve the skills extension?

**Decision**: Yes, with no library change and no fork. The repo's `rmcp = "3.9"` already resolves to 3.15.0 in `Cargo.lock`, and 3.15 has **typed, first-class support for SEP-2640** (found while implementing T017): `ServerHandler::list_skills`, `get_skill`, `read_resource_directory`, the model types `Skill`, `SkillFrontmatter`, `SkillResource`, `SkillResources`, `CacheScope`, and `ServerCapabilities::builder().enable_skills_with_directory_read()`. We implement those typed handlers over the embedded skills (not rmcp's filesystem-backed `SkillCatalog`, which would read the disk at request time). The earlier plan to route `on_custom_request` is therefore unnecessary. Facilities used:

| Need | `rmcp` 3.15.0 facility (verified in source) |
|---|---|
| Declare `capabilities.extensions["io.modelcontextprotocol/skills"]` | `ServerCapabilities::builder().enable_extensions_with(ExtensionCapabilities)`; `ExtensionCapabilities = BTreeMap<String, JsonObject>` (`model/capabilities.rs`). |
| Declare `resources` capability (required alongside) | `.enable_resources()`. |
| Serve `skills/list`, `skills/get`, `resources/directory/read` | `ServerHandler::on_custom_request(CustomRequest { method, params, .. }) -> Result<CustomResult(Value), McpError>` (`handler/server.rs`); the default returns `METHOD_NOT_FOUND`, which is exactly what the extension wants for `resources/directory/read` when `directoryRead` is false. |
| Serve `resources/list`, `resources/read` | The standard `ServerHandler::list_resources` and `read_resource`. |
| Protocol revision `2026-07-28` | `ProtocolVersion::V_2026_07_28` exists. |
| `-32602` / `-32603` | `McpError` with `ErrorCode::INVALID_PARAMS` / `INTERNAL_ERROR`. |

**Rationale**: Reading the source settled it. The constitution's spike exception is not needed. Instead the first implementation task is a test-first walking skeleton: a scripted client sends `initialize`, `skills/list`, `skills/get`, `resources/read` and checks the capability. If the skeleton fails on something the source reading missed (for example, `_meta` handling for custom requests when the base protocol revision has no `initialize`), that is recorded here and the plan is amended before more code is written.

**Open detail to confirm in the skeleton (not a blocker)**: protocol revision `2026-07-28` has no `initialize` (`ProtocolVersion::has_initialize`), so a client may send `server/discover` or similar and may carry `_meta` on every request. `rmcp` handles that layer; the handler only reads `params.uri` and `params.cursor`. The skeleton test covers one client of each style that `rmcp` supports.

**Alternatives considered**: (a) Fork or patch `rmcp` for extension methods: unnecessary. (b) Hand-roll JSON-RPC for the skills methods beside `rmcp`: duplicates transport handling and risks stdout contamination (INV-I2). (c) Ship the fallback tool only and add the extension later: rejected by the owner ("MCP from the start").

## R2. Which protocol and extension revision do we target?

**Decision**: Implement the Beta revision of the extension as published at planning time (2026-12-18), targeting base protocol `2026-07-28` or later, and record the extension spec commit in `contracts/mcp.md`. Responses always include `resultType: "complete"`, `ttlMs` and `cacheScope`.

- `ttlMs`: `86400000` (24 h). Content is immutable per binary version; clients re-list on reconnect anyway.
- `cacheScope`: `"public"` (identical for every client; no per-user data). The extension page shows `"public"` and defers other values to the base spec; the plan task verifies the allowed set against the base spec and falls back to the most conservative documented value if `"public"` is not allowed.
- `resources` per skill is always an **array** (never `"dynamic"`), complete, every file once, each with `size` and `digest` (`sha256:<64 lowercase hex>`); consent in hosts is bound to that set.
- `directoryRead: true`: we can serve directory listings cheaply from the embedded tree, and `resources/directory/read` lets hosts walk a skill without listing everything. It adds one method; implemented.
- The extension is Beta and "may make breaking changes": a conformance test pins our understanding (shapes) and the contract notes the pinned revision.

**Alternatives**: `directoryRead: false` (less surface, but hosts then rely on the full `resources` array only; rejected because cost is small).

## R3. How are skills embedded in the binary?

**Decision**: A `build.rs` in `boxscape-core` walks the top-level `skills/` directory in sorted order and generates `$OUT_DIR/skills_embedded.rs`, a `static` table of `(path, include_bytes!(abs path))` entries, emitting `cargo:rerun-if-changed` for the directory and every file. No new runtime dependency; fully deterministic (sorted, forward-slash paths); the core stays pure (embedded data is not I/O, INV-D2).

**Rationale**: Zero new crates (Principle VII). `include_dir` would be fine technically but adds a proc-macro crate and its tree for something 60 lines of build script does.

**Consequences**: `build.rs` is not production-runtime code but is subject to the workspace lints (no `unwrap`; propagate errors with `?` and print `cargo::error=`). `boxscape-core` reads `../../skills` at build time; the crate is unpublished today (version 0.1.0, workspace-only). If core is ever published, `skills/` must move inside the crate; recorded as a known constraint.

**Alternatives**: `include_dir` crate (rejected, above); `rust-embed` (runtime filesystem fallback in debug builds breaks INV-D2); a checked-in generated `.rs` (large diff noise, drift risk).

## R4. Hashing

**Decision**: Add `sha2` (`0.10`, already in `Cargo.lock` transitively, MIT OR Apache-2.0) as a direct dependency of `boxscape-core` for file digests (MCP `digest`, install marker). It is pure computation; allowed by INV-D2. `cargo deny` already allows its licenses. Lowercase hex via a small local formatter (no `hex` crate).

**Alternatives**: write SHA-256 by hand (rejected: security-sensitive, no value); `blake3` (not what the extension specifies).

## R5. Frontmatter parsing

**Decision**: Reuse `boxscape-core`'s own YAML parser (`yaml::parser::parse`) on the text between the `---` fences. Frontmatter allowed by the Agent Skills spec is flat scalars and a `metadata` map of scalars; our parser accepts block-style YAML and rejects flow/anchors, which matches our authoring rules. Skills keep to that subset; the skills test enforces it.

**Rationale**: no second YAML implementation. The parser takes `Limits`, giving INV-S1 coverage for free.

**Risk**: the parser is diagram-shaped; if it rejects valid frontmatter (for example a `description` with a colon in a plain scalar), authors quote the value. Task: spike-free check in the first core test.

## R6. Where do install and export write, and how safely?

**Decision**: Effects live in `boxscape-cli`; `boxscape-core` provides the **pure planner**.

1. CLI resolves the target root (see contracts/cli.md), canonicalizes the user-named directory (`<dir>` for `--claude`/`--agents`, the home directory for `--user`; it MUST exist, else `skills.io` with a hint), creates the host's skills folder below it (`.claude/skills` or `.agents/skills`) with `create_dir_all` while refusing symlinked components below the named directory, removes stale `.<name>.boxscape-tmp` and backup folders left by an interrupted run (so an interrupted install converges on the next run without `--force`), and **reads** the current state of each owned skill folder (marker, file list, digests) into a `TargetState` value.
2. Core `skills::install::plan(embedded, state, options) -> InstallPlan` returns, per skill, one action: `create`, `update`, `unchanged`, or `refuse{reason}`, plus the file operations. Pure; unit and property tested without a filesystem.
3. CLI executes the plan: for each skill, write the new tree to a sibling temp directory (`.<name>.boxscape-tmp`) inside the same parent, then `rename` over the old folder (move the old one aside first, remove after success). Failure leaves the previous folder or nothing, never a partial one. On Windows, rename-over-existing-directory is not atomic, so the old folder is renamed to a backup name first, then the new one renamed in, then the backup removed; failure restores the backup.
4. **Path safety (INV-S4)**: every write path is `root/<skill>/<relative>` with `<skill>` and `<relative>` from the embedded table (validated at build and test time: no `..`, no absolute, no `\`, no empty or `.` segments). The root and each skill folder are checked with `symlink_metadata`; a symlinked skill folder or a symlinked ancestor inside the root is refused (`skills.path_escape`) unless it is the root itself the user named (users may symlink `.claude/skills` deliberately; the symlinked root is followed once, and we never follow links *inside* it).
5. **Ownership**: marker file `.boxscape-skill.json` in each installed skill folder:
   `{"schema_version":"1","tool":"boxscape","tool_version":"0.1.0","skill":"draw-diagram","files":{"SKILL.md":"sha256:…", …}}`.
   *Pristine* = marker parses, `skill` matches the folder, the set of files (excluding the marker) equals `files` and every digest matches. Pristine and equal to shipped: `unchanged`. Pristine and different: `update` (also removes files the new version no longer ships). Anything else (no marker, extra/missing/changed file, unparsable marker): `refuse` unless `--force`.
6. `--force` replaces only the **named boxscape skill folders** (the six names), never other folders in the target. Anything else in the skills directory is never read beyond its existence, never touched.
7. `export <dir>`: same planner with `marker: false`, target is the directory itself; refuses a non-empty `<dir>/<skill>` folder without `--force` (no ownership to check).

**Alternatives**: do all in core with `std::fs` (violates INV-D2); copy file by file in place (partial states); trust a version-only marker (silently overwrites user edits; rejected in clarification).

## R7. Example discovery (`find_example`)

**Decision**: Every example file under `skills/<skill>/examples/` starts with a metadata comment block:

```yaml
# title: Decision diamond with yes/no branches
# description: A flowchart decision with two labeled exits sized so labels clear the markers.
# tags: flowchart, decision, labels, diamond
# expect: route.marker_clearance        (optional; only for deliberate mistakes)
```

Comments are preserved by canonical form, so a canonical file can carry them. Core builds an in-memory index at first use (deterministic). Ranking: tokenize query and fields on non-alphanumerics, lowercase, strip one trailing `s` (cheap plural fold). Score = sum over distinct query tokens: tag exact 5, title token 3, file-name token 2, skill-name token 2, description token 1. Matches require score > 0; sort by score desc, then skill, then path. `limit` default 5, max 20. No match: empty list and a hint listing the tags available.

**Rationale**: deterministic, explainable, dependency-free, enough for ~30 examples. Tests require each example be found by its own title (rank 1) so metadata quality is enforced.

**Alternatives**: embeddings or fuzzy libraries (non-deterministic or heavy, network or model); a hand-curated index file (drifts).

## R8. Test-time checking of skill content

**Decision**: A `skills_content` integration test suite in core (using only embedded content), plus CLI and MCP crate tests for parity and flags/tools.

- **Fenced blocks**: parse Markdown fences by hand (a tiny fence scanner; no markdown crate). Info string: language then optional `key=value` tokens.
  - ```` ```yaml ```` containing `boxscape:` as its first key: diagram. Must resolve with zero diagnostics and be canonical, unless `expect=<code>[,<code>]`, then it must produce exactly those codes (any severity) and no others.
  - ```` ```sh ```` blocks whose lines start `boxscape `: each command is run through the real binary with `--help` appended (clap reports an unknown flag or subcommand before it prints help; exit 0 means the command shape is valid). No lib target is needed in the CLI crate.
  - ```` ```json tool=<name> ````: the JSON arguments are checked against that tool's input schema as reported by `tools/list` from the real MCP binary. No JSON Schema crate is added (Principle VII); the test checks the flat schemas boxscape tools use: no keys outside `properties` when `additionalProperties` is false, every `required` key present, and JSON types (`string`, `integer`, `boolean`) match.
  - Anything else is not checked.
- **Example files** (`examples/*.boxscape.yaml`): same rules as diagram blocks, with `# expect:` taking the place of `expect=`; metadata required and unique titles.
- **Diagnostic codes**: any code span whose text matches `^[a-z]+\.[a-z_]+$` and whose group prefix is a known group (`syntax yaml schema ref value layout route limit anchor theme text id number meta` and so on, derived from `diag::code::ALL`) MUST be in `code::ALL`. File names like `a.yaml` have a non-group prefix and are ignored.
- **Links**: relative Markdown links resolve to embedded files (normalizing `..`); cross-skill links resolve to another skill's `SKILL.md`; no absolute filesystem paths; no `http` links to the boxscape website with versioned paths (docs links are allowed to the stable docs index only).
- **Frontmatter, size**: `name` equals folder and matches `^[a-z0-9]+(-[a-z0-9]+)*$` (max 64); `description` non-empty, at most 1024; `SKILL.md` under 500 lines; at most 512 files; total at most 16 MiB (much stricter in practice: a per-skill soft cap of 512 KiB to keep the binary small, asserted in test).
- **Gotchas**: every specialist has a `## Gotchas` heading; each gotcha is a `### <title>` containing a code span with a diagnostic code or the literal text `No diagnostic`. A gotcha that cites a code SHOULD link an example whose `expect` includes it (enforced for specialists: at least one `expect` example per cited code across the skill set).
- **Generated sections**: regions delimited by `<!-- boxscape:generated NAME -->` and `<!-- /boxscape:generated -->`; `cargo xtask docs` rewrites them; CI already does `git diff --exit-code` after `cargo xtask docs` and extends to `skills/`. A unit test also recomputes each region and compares (so `cargo test` alone catches drift).

**Rationale**: reuses existing validators; no new markdown dependency; failure messages name skill, line, code.

## R9. CLI command shapes and exit codes

**Decision**: Add `skills` with subcommands `list`, `show`, `examples`, `export`, `install`. Output default is plain text for `list` and `examples` (one item per line, easy for an LLM to read) and `--format json` on every subcommand (INV-I5). `show` prints the file as-is; `--format json` wraps it in an envelope with metadata. Exit codes follow INV-C4: usage `2`, unknown skill/file or refusal `3`, I/O failure `4`. The `skills.*` error codes are defined in `contracts/errors.md`, are a separate family from diagram diagnostics, and are emitted as structured errors on stdout in JSON mode and as `code: message (hint)` on stderr in text mode.

**Alternatives**: put skills under `boxscape skill` singular (inconsistent with list); one `skills show --examples`: rejected, search deserves its own verb.

## R10. Migration of `.agents/skills/boxscape-format`

**Decision**: Every numbered rule in that skill (14 today) is mapped to exactly one shipped skill in the content plan (plan.md, "Content plan"). The developer skill then keeps: a pointer (`boxscape skills show draw-diagram`), the "When you change the format" checklist (extended with "update the affected skills", per Principle IX), the BOXSCAPE_BLESS workflow, and the diagnostics-interpretation list. Authoring rules are deleted from it. A test asserts the developer skill does not contain a rule list (it must stay under 40 lines).

## R11. Host skill directories for `install`

**Decision**: `--user --host claude` → `$HOME/.claude/skills` (on Windows `%USERPROFILE%\.claude\skills`); `--user --host agents` → `$HOME/.agents/skills`; `--claude <dir>` → `<dir>/.claude/skills`; `--agents <dir>` → `<dir>/.agents/skills`. Home is resolved from `HOME` (or `USERPROFILE` on Windows) by the CLI; missing home is a structured error. `--dest <path>` is **not** added (YAGNI; `export` covers arbitrary paths). Exactly one of `--user`, `--claude`, `--agents` is required (clap `ArgGroup`).

## R12. Skill size budget

`draw-diagram` target 250 to 400 lines; each specialist 150 to 350 lines plus `references/` and 4 to 8 examples. Total embedded content is expected under 400 KiB. Rendered PNGs are **not** shipped (assumption stands): skills tell the agent to render and look. This keeps the binary small and avoids snapshot churn.

## R13. Server `instructions`

**Decision**: Set the MCP server `instructions` string to a short paragraph: what boxscape is, that skills exist, "start with the `draw-diagram` skill (resource `skill://draw-diagram/SKILL.md`, or the `get_skill` tool with name `draw-diagram`), and use `find_example` to find a worked example." Kept under 600 characters.
