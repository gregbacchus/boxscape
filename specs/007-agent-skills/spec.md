# Feature Specification: Shipped Agent Skills

**Feature Branch**: `007-agent-skills`

**Created**: 2026-12-18

**Status**: Implemented (agent trials, T057, still to run)

**Input**: User description: "Agent skills for boxscape. Boxscape ships agent skills (Agent Skills format) embedded in the binary so AI agents can learn to draw diagrams from the tool itself, exposed through the CLI (`skills list|show|install|export`) and through MCP (the `io.modelcontextprotocol/skills` extension plus a `get_skill` tool fallback). A general `draw-diagram` skill plus specialist skills named for the activity, each with a Gotchas section tied to diagnostic codes. Per constitution Principle IX (v0.5.0)."

## Overview

Boxscape's users are AI agents. Today an agent learns the format from the website or from a developer-only skill in this repository (`boxscape-format`), neither of which travels with the tool. An agent that has only the binary, or only the MCP server, has no way to learn that connector ends need room for their labels, that a swim lane must be sized for its tallest step, or that `size: fit` leaves an extra gap around a lone corner text. It finds out by failing validation, or worse, by producing a diagram that validates but looks wrong.

This feature ships **skills** with the tool: self-contained, versioned instruction bundles in the Agent Skills format (a `SKILL.md` with `name` and `description` frontmatter, plus supporting `references/` and example files). Skills are:

1. **Authored once** and embedded in the binary, so the version of the guidance always matches the version of the tool (constitution Principle IX).
2. **Discoverable and readable** through the CLI (`boxscape skills list`, `show`, `examples`) and through MCP (the `io.modelcontextprotocol/skills` extension, `skill://` resources, and `get_skill` and `find_example` tools for clients that lack the extension). Both serve byte-identical content (INV-C5).
3. **Installable** into the places agent hosts look for skills (`boxscape skills install`), or exportable as plain folders (`skills export`).
4. **Kept honest by tests**: every example validates, every diagnostic code a skill cites exists, limits hold (Principle IX).

### The skill set

Skills are named for the activity a user asks for, so an agent selects them reliably.

| Skill | Purpose |
|---|---|
| `draw-diagram` | The entry point. Workflow (write, validate, render, inspect the image, fix), a format primer, two small complete examples, core layout, alignment and sizing guidance, the most common gotchas, and links to the specialists. |
| `draw-flowchart` | Process and decision flows: shapes for steps and decisions, spacing and alignment on a grid, branch labels, loops. |
| `draw-swimlane-diagram` | Lanes by actor or system: lane sizing, columns, crossing lanes, handoffs. |
| `draw-architecture-diagram` | Layered and nested systems: containers, tiers, grouping, cross-boundary connectors. |
| `route-diagram-connectors` | Connector routing, anchors, spacing of multiple ends, waypoints, labels and marker clearance, avoiding crossings. |
| `fit-diagram-text` | Fit sizing, text zones, badges, overflow: making text and boxes agree. |

Every specialist has a **Gotchas** section: mistakes agents commonly make, each tied to the diagnostic code that reveals it (for example `route.marker_clearance`, `layout.text_overflow`, `layout.overflow`), each saying how to **avoid** the mistake while writing, not only how to fix it afterward.

The developer skill `.agents/skills/boxscape-format` is superseded: its authoring knowledge moves into the shipped skills, and the developer skill becomes a short pointer, so there is exactly one source of truth.

Out of scope: auto-layout (the format has none; skills teach manual layout); skills for tools other than boxscape; a skill marketplace or remote fetching; executable scripts inside skills; element types the format does not support yet (skills mark them planned or omit them); localization.

## Clarifications

### Session 2026-12-18

- Q: Which host does `skills install --user` install for? → A: `--user` requires `--host claude|agents`; with no host it errors with the valid hosts in the hint. Hosts are never guessed.
- Q: How does a skill mark an example that deliberately shows a mistake? → A: An info string on the code fence, e.g. ` ```yaml expect=route.marker_clearance `, naming the diagnostic code(s) the example must produce. Every unmarked diagram block must validate with no errors and be canonical. Blocks that are not diagrams use a different language tag and are not checked as diagrams.
- Q: How do clients without the skills extension discover skills? → A: One tool, `get_skill`: with no name it lists skills (name and description), with a name it returns that `SKILL.md`, with a name and file path it returns that file. There is no separate list tool.
- Q: How does install tell an untouched installed folder from an edited one? → A: Each installed skill folder holds a marker file recording the tool version and a sha-256 digest per file. Install recomputes the digests: all match means pristine (safe to update or skip as unchanged); any mismatch, extra file, or missing marker means refuse without `--force`.
- Q: Where do a skill's diagram examples live? → A: In the skill's own folder (for example `draw-flowchart/examples/*.boxscape.yaml`), shipped as-is and executed by the skill tests; `examples/` stays the home of format-documentation examples. No build-time copying between them.

### Session 2026-12-18 (find example)

- Q: Should agents be able to search for a worked example directly? → A: Yes (owner). A `find_example` MCP tool and a matching CLI command `boxscape skills examples <query>` search every shipped skill's examples by what they show (for example "swim lane with labeled connectors", "diamond decision", "badge") and return ranked matches, each with its skill, path, title, description, tags, and optionally the full file content. Search is deterministic keyword matching over example metadata (title, description, tags, skill name, and the file name); no network and no embeddings. Every example file carries that metadata, and tests require it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - An agent learns to draw a diagram from the tool alone (Priority: P1)

An agent connected to the boxscape MCP server (or with only the CLI on its path) is asked to "draw a flowchart of our signup process". It discovers the skills, reads `draw-diagram`, follows it to `draw-flowchart`, writes a diagram, validates it, renders it, and inspects the result, with no website, repository, or prior knowledge.

**Why this priority**: This is the point of the feature. Everything else delivers or protects this.

**Independent Test**: With only the binary available, list the skills, show `draw-diagram` and `draw-flowchart`, copy a documented example, and validate and render it: all steps succeed using only content the tool served.

**Acceptance Scenarios**:

1. **Given** the CLI, **When** an agent runs `boxscape skills list --format json`, **Then** it receives every shipped skill with its name and description, in a stable order.
2. **Given** the CLI, **When** an agent runs `boxscape skills show draw-diagram`, **Then** the full `SKILL.md` is written to stdout and nothing else.
3. **Given** the MCP server, **When** a client that supports the skills extension connects, **Then** the server declares the extension and lists the same skills with the same names, descriptions and content as the CLI.
4. **Given** the MCP server and a client without the skills extension, **When** the client lists tools and reads the server instructions, **Then** it finds a `get_skill` tool and an instruction pointing at `draw-diagram`, and `get_skill` returns the same content.
5. **Given** a skill that mentions another skill or a supporting file, **When** the agent follows the reference, **Then** the target exists and is retrievable the same way.

---

### User Story 2 - Skills prevent common layout mistakes (Priority: P1)

An agent drawing a swim-lane diagram with labeled connectors follows the skills and produces a diagram with no layout warnings on the first or second try, because the skills told it up front to leave room for connector text, size lanes for their tallest step, and align on a grid.

**Why this priority**: The value of the skills is measured in better diagrams, not in served bytes. The gotchas are the content that distinguishes this from the reference docs.

**Independent Test**: For each gotcha, a worked example demonstrates the mistake (producing the named diagnostic) and the avoidance (producing none), both executed by tests.

**Acceptance Scenarios**:

1. **Given** the `route-diagram-connectors` skill, **When** an agent reads its Gotchas, **Then** each entry names a diagnostic code, shows the mistake, and shows how to avoid it before validating.
2. **Given** any skill example marked as a diagram, **When** the test suite runs, **Then** the example parses, validates with no errors, and is in canonical form.
3. **Given** an example that is meant to demonstrate a mistake, **When** the test suite runs, **Then** it produces exactly the diagnostic code the skill names.

---

### User Story 2b - Find a worked example by what it shows (Priority: P2)

An agent knows what it wants to draw (a decision diamond with yes/no branches, a lane crossing, a badge on a box) but not which skill holds a matching example. It searches examples and gets back the best matches with their content, then adapts one.

**Why this priority**: Agents learn fastest by adapting a working example; search removes the need to read whole skills to find one.

**Independent Test**: Query a phrase that describes a shipped example and see that example ranked first, in both the CLI and MCP, with identical results.

**Acceptance Scenarios**:

1. **Given** the MCP server, **When** an agent calls `find_example` with `query: "decision diamond yes no"`, **Then** it receives up to a default number of ranked matches, each with skill, path, title, description, tags, and a score, in a deterministic order.
2. **Given** `include_content: true`, **When** the call is made, **Then** each match also carries the full example file content.
3. **Given** `boxscape skills examples "swim lane" --format json`, **When** run, **Then** the output is identical to the MCP result for the same query and options.
4. **Given** a query with no matches, **When** run, **Then** the result is an empty list with a hint suggesting broader terms and listing the available tags, not an error.
5. **Given** an optional `skill` filter or `tag` filter, **When** supplied, **Then** only matching examples are searched.

---

### User Story 3 - Install skills where an agent host looks for them (Priority: P2)

A user wants Claude Code (or another Agent Skills host) to know how to draw boxscape diagrams in a project, or everywhere for them, without wiring up MCP. They run `boxscape skills install --claude .` or `boxscape skills install --user`.

**Why this priority**: Many agent setups use filesystem skills rather than MCP. It extends reach, but the content (US1) comes first.

**Independent Test**: Install into a temporary directory, check the expected folders and files appear, run install again and see no change, then modify an installed file and see install refuse without `--force`.

**Acceptance Scenarios**:

1. **Given** a project directory, **When** the user runs `boxscape skills install --claude <dir>`, **Then** every skill is written under `<dir>/.claude/skills/<name>/` as plain Agent Skills folders.
2. **Given** the same directory, **When** the user runs `boxscape skills install --agents <dir>`, **Then** the skills are written under `<dir>/.agents/skills/<name>/`.
3. **Given** `--user --host claude` (or `--host agents`), **When** the command runs, **Then** the skills are written to that host's user-level skills directory, without needing a project directory; **When** `--host` is missing, **Then** it errors listing the valid hosts and writes nothing.
4. **Given** skills already installed by boxscape, **When** the same version is installed again, **Then** nothing changes and the result says so (idempotent); **When** a newer version is installed, **Then** the boxscape-owned folders are updated.
5. **Given** a target folder with the same name that boxscape did not install, **When** install runs without `--force`, **Then** it refuses with a structured error naming the folder and a hint; with `--force` it replaces it.
6. **Given** `--dry-run`, **When** install runs, **Then** it reports every path it would write and writes nothing.
7. **Given** `skills export <dir>`, **When** it runs, **Then** it writes the same skill folders to `<dir>` with no host-specific layout and no ownership marker.

---

### User Story 4 - Skills cannot silently go stale (Priority: P2)

A contributor adds a format property, renames a diagnostic code, or changes a CLI flag. The build fails until the skills are updated to match.

**Why this priority**: Principle IX makes this a governance requirement; without it the skills decay and mislead agents.

**Independent Test**: Rename a diagnostic code cited in a skill (or break an example) and observe a test failure that names the skill and the problem.

**Acceptance Scenarios**:

1. **Given** a skill citing a diagnostic code that no longer exists, **When** tests run, **Then** a test fails naming the skill, the line, and the code.
2. **Given** a skill containing a diagram example that fails validation or is not canonical, **When** tests run, **Then** a test fails naming the skill and example.
3. **Given** a skill whose frontmatter is missing `name` or `description`, whose `name` differs from its folder, or that exceeds the size and file-count limits, **When** tests run, **Then** a test fails.
4. **Given** a generated section (token lists, code tables) that is out of date, **When** the drift check runs, **Then** it fails with the command to regenerate.
5. **Given** a feature's `tasks.md` with no skills task, **When** `/speckit-analyze` runs, **Then** it reports the omission (constitution).

---

### User Story 5 - One source for authoring knowledge (Priority: P3)

A contributor looking for "how do I write a boxscape diagram" finds one place. The old developer skill points to the shipped skills instead of duplicating them.

**Why this priority**: Prevents two diverging copies; low effort once the shipped skills exist.

**Independent Test**: The developer skill contains no authoring rules of its own, only the pointer and the contributor-only parts (for example, how to bless conformance files).

**Acceptance Scenarios**:

1. **Given** the repository, **When** a contributor opens `.agents/skills/boxscape-format`, **Then** it states that the authoring guidance lives in the shipped `draw-diagram` skill and gives the command to read it.
2. **Given** the shipped skills, **When** compared with the former developer skill, **Then** every authoring rule it contained is present in a shipped skill.

---

### Edge Cases

- A skill name not found (`skills show nope`): structured error, code stable, hint lists valid names, exit code per the documented scheme.
- `skills show draw-diagram/references/missing.md`: not-found error naming the skill and listing its files.
- Path traversal in `show` or `install` arguments (`../`, absolute paths, symlinked targets that escape the root): rejected with a structured error (INV-S4).
- The directory the user names (`<dir>`, or the home directory for `--user`) does not exist: structured error with a hint. The host folder below it (`.claude/skills`, `.agents/skills`) is created when missing.
- Install into a read-only location or failing mid-way: no partially updated skill is left; the error names the folder.
- Two installs racing, or an interrupted install: the next install converges without `--force`.
- A user edits an installed skill: install detects it is no longer pristine and refuses without `--force`, so edits are never lost silently.
- A client calls the skills MCP methods without the extension having been negotiated, or asks for a skill URI that is not a `SKILL.md`: the spec's invalid-params error.
- A client reads a supporting file by `skill://` URI directly, without listing first: it works.
- A client asks for a skill resource list larger than the spec limits: cannot happen; the build verifies the 512-file and 16 MiB limits per skill.
- Output determinism: `list`, `show`, `export`, MCP responses are byte-identical across runs and platforms (INV-D1).
- A deliberately wrong example without an `expect=` marker fails the tests; an `expect=` marker naming a code the example does not produce also fails.

## Requirements *(mandatory)*

### Functional Requirements

**Content**

- **FR-001**: The tool MUST ship the skills `draw-diagram`, `draw-flowchart`, `draw-swimlane-diagram`, `draw-architecture-diagram`, `route-diagram-connectors`, and `fit-diagram-text`, in the Agent Skills format: a folder per skill whose `SKILL.md` begins with frontmatter containing `name` (equal to the folder name) and `description`.
- **FR-002**: `draw-diagram` MUST cover: the write, validate, render, inspect, fix workflow including how to read diagnostics and how to look at the rendered image; a format primer; at least two complete, working examples; core guidance on layout, alignment, and sizing; the most common gotchas; and links to each specialist with a one-line "use when".
- **FR-003**: Each specialist MUST contain worked examples that cover its subject in depth, and a **Gotchas** section. Each gotcha MUST name the diagnostic code that reveals it (or state that no diagnostic exists), describe how to avoid the mistake while writing, and where practical link to a demonstrating example.
- **FR-004**: Skill descriptions MUST state what the skill does and when to use it, in the words a user would use to ask for it, so that hosts select the right skill.
- **FR-005**: A `SKILL.md` MUST stay short enough to be read in one step (under 500 lines); detail goes in `references/` files that the skill links to and that are retrieved only when needed.
- **FR-006**: Skills MUST describe only behavior that exists; planned features are labeled planned or omitted (Principle IX, Principle VIII).
- **FR-007**: The authoring knowledge in the developer skill `boxscape-format` MUST be carried into the shipped skills, and that developer skill MUST be reduced to a pointer plus contributor-only guidance.
- **FR-008**: Content that is derivable from the code (theme tokens, hue classes, diagnostic code tables, limits) MUST be generated into the skills, not hand-copied, with a drift check.

**Single source and parity**

- **FR-009**: All skill content MUST come from one source embedded in the binary; the CLI and MCP MUST serve byte-identical content for the same skill and file (INV-C5, Principle II).
- **FR-010**: The set of skills, their order, and their file lists MUST be deterministic (INV-D1).

**CLI**

- **FR-011**: `boxscape skills list` MUST list every skill with name and description; with `--format json` the output is a versioned, stable structure (INV-C3, INV-I5).
- **FR-012**: `boxscape skills show <name>` MUST print the skill's `SKILL.md`; `show <name>/<file>` MUST print a supporting file; `show <name> --files` MUST list the skill's files. stdout carries only the result (INV-I1).
- **FR-013**: `boxscape skills export <dir>` MUST write every skill as a plain folder under `<dir>`, byte-identical to the served content, with no ownership marker.
- **FR-014**: `boxscape skills install` MUST write skills into a host skills directory selected by a target flag: `--user` (the user-level skills directory of the host named by the required `--host claude|agents`), `--claude <dir>` (`<dir>/.claude/skills`), and `--agents <dir>` (`<dir>/.agents/skills`). Exactly one target MUST be required; with none, it errors with the valid targets in the hint (no interactive prompt, INV-I3).
- **FR-015**: Install and export MUST accept `--dry-run` (report, write nothing) and `--format json`. Install MUST accept `--force`. An optional skill-name filter MAY restrict which skills are written.
- **FR-016**: Install MUST write only folders named after boxscape's own skills, and MUST mark each installed folder as installed by boxscape, recording the tool version and a content fingerprint, so that updates and drift are detectable: the marker is a file inside the folder holding the tool version and a sha-256 digest of every other file in it.
- **FR-017**: Install MUST be idempotent: reinstalling identical content changes nothing and reports `unchanged`. Installing a newer version MUST update folders that are unmodified. A folder is **pristine** only if its marker is present and every file's digest matches and no file is extra or missing. A folder that is not pristine MUST NOT be overwritten without `--force`; the error names the folder and says how to proceed.
- **FR-018**: Install MUST NOT leave a partially written skill folder after a failure, and MUST NOT delete anything it does not own; it MUST remove files from an owned folder that the newer version no longer ships.
- **FR-019**: Install, export and show MUST validate and resolve every path, MUST reject traversal and symlink escape, and MUST write only inside the chosen target (INV-S4).
- **FR-020**: Every skills command MUST use the documented exit codes and structured errors with stable codes, messages and hints (INV-C2, INV-C4); errors are in the generated error-code reference.

**MCP**

- **FR-021**: The MCP server MUST implement the `io.modelcontextprotocol/skills` extension: declare it in its capabilities (together with the resources capability), implement `skills/list` and `skills/get`, serve every file of every skill as a `skill://<skill-name>/<path>` resource with the proper media type, and serve directory resources for skill folders.
- **FR-022**: `skills/list` and `skills/get` MUST return, for each skill, its URI, verbatim frontmatter, and its file list with sizes and sha-256 digests, as the extension requires; reading a file uses ordinary resource reads. Unknown URIs return the specified invalid-params error.
- **FR-023**: Every skill MUST satisfy the extension's limits (at most 512 files and 16 MiB per skill); the build MUST verify this.
- **FR-024**: The MCP server MUST provide a `get_skill` tool (read-only, annotated as such) that takes an optional skill name and optional file path: with no name it returns the skill list (the same content as `skills list`), with a name it returns that `SKILL.md`, and with a name and file path that file (the same content as `skills show`), so clients without the extension can use skills. Its description is written for an LLM reader and gives an example (INV-I6).
- **FR-024a**: The MCP server MUST provide a read-only `find_example` tool taking `query` (text), optional `skill`, optional `tag`, optional `limit` (default 5, a documented maximum), and optional `include_content` (default false), and returning ranked matches (skill, path, title, description, tags, score, and content when requested). Ranking is deterministic keyword matching over example metadata; equal scores are ordered by skill then path (INV-D1). `boxscape skills examples <query>` with the same options MUST return identical results (INV-C5). A query with no match returns an empty list plus a hint, not an error.
- **FR-024b**: Every example file in a skill MUST carry metadata (title, description, tags) in a leading comment block, and tests MUST fail when it is missing or when an example is not findable by its own title.
- **FR-025**: The server instructions MUST tell an agent that skills exist and to start with `draw-diagram`, naming both access paths.
- **FR-026**: Serving skills MUST NOT write anything but protocol bytes to stdout (INV-I2) and MUST NOT access the filesystem or network at request time; content is embedded. The skills methods MUST also work for clients that send no `_meta` on requests (older protocol revisions), always including the result fields the extension requires.

**Quality**

- **FR-027**: Tests MUST verify, for every skill: frontmatter validity and name-equals-folder; size and file-count limits; every relative link resolves to a shipped file; every referenced skill exists.
- **FR-028**: Tests MUST verify that every diagram example in a skill parses, validates without errors, and is canonical, except blocks whose code-fence info string says `expect=<code>[,<code>]`, which MUST produce exactly those diagnostic codes. Example files live in the skill's own folder and are executed by the skill tests; a skill does not depend on `examples/` at install or serve time (INV-Q4).
- **FR-028a**: Examples in skills MUST show best practice: minimal, relying on defaults and container layout, and setting `at`, `size`, `anchor` or other properties only where the example is about that property. Examples build up: a minimal base, then variations that each add one setting. Tests MUST fail when a skill diagram sets `anchor: [start, start]` outside an example tagged `anchor`. The same standard applies to `examples/` and website pages other than hand-derived geometry fixtures (`examples/geometry/`).
- **FR-028b**: Every example shown in website documentation MUST be accompanied by its rendered image, so a reader new to the format sees what the YAML produces. The image is the PNG the example tests already write, never a hand-made copy, so it cannot drift.
- **FR-029**: Tests MUST verify that every diagnostic code, CLI flag, and MCP tool name a skill mentions exists in the tool.
- **FR-030**: Tests MUST verify CLI/MCP content parity, install behavior (idempotence, refusal, force, dry-run, path safety), and the MCP methods over a scripted client.
- **FR-031**: README, the website, and `examples/` MUST be updated in the same change: a skills guide page, generated reference for the `skills` commands and the new error codes, and at least one example per skill (Principle VIII, IX). New invariants MUST be recorded in a new category K (INV-K*) in `invariants.md`.

### Key Entities

- **Skill**: a named folder of files (a `SKILL.md` plus supporting files) with a name and description; the unit of listing, serving, and installing.
- **Example**: a diagram file in a skill's `examples/` folder, with title, description, and tags metadata; the unit `find_example` searches.
- **Skill file**: one file within a skill, addressed by `<skill>/<relative path>` in the CLI and by a `skill://` URI in MCP; has a media type, size, and digest.
- **Gotcha**: a documented common mistake, tied to a diagnostic code, with an avoidance and (where practical) a demonstrating example.
- **Install target**: a host skills directory selected by a flag (`--user --host <host>`, `--claude <dir>`, `--agents <dir>`).
- **Ownership marker**: a record in an installed skill folder stating boxscape installed it, with tool version and content fingerprint.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An agent with only the boxscape binary can go from a plain-language request to a validated, rendered diagram using only content served by `skills list` and `skills show`, with no external documentation.
- **SC-002**: For each of the five specialist skills, an agent following the skill to draw a representative diagram in its domain produces a diagram with zero errors, and in at least 90% of at least 5 trial runs per specialist also zero layout warnings, versus a measured baseline of the same runs without skills. (Trials are recorded in `trials.md`, not part of CI.)
- **SC-003**: 100% of gotchas cite a diagnostic code or an explicit "no diagnostic", and 100% of cited codes exist, checked on every test run.
- **SC-004**: 100% of diagram examples in skills validate and are canonical on every test run; a deliberate break of any one is caught by the suite.
- **SC-005**: The CLI and MCP serve byte-identical content for every file of every skill, verified for the full set.
- **SC-006**: Installing to any target and installing again results in zero changed files; a hand-edited installed skill is never overwritten without `--force`.
- **SC-007**: A change that renames or removes a diagnostic code, a documented flag, or a documented format property cited in a skill fails the test suite in the same change.
- **SC-008**: `draw-diagram` is readable in one step (under 500 lines) and every specialist `SKILL.md` likewise; detailed material is reached by explicit links.
- **SC-009**: A skills-aware MCP client discovers and lists the skills with no configuration beyond connecting, and a client without the extension can reach the same content through the fallback tool.

## Assumptions

- Skills follow the Agent Skills specification (agentskills.io) unchanged; boxscape adds no frontmatter fields it depends on. Extra boxscape information, if any, lives in `metadata` under a boxscape prefix.
- The MCP skills extension is at Beta and written against protocol revision 2026-07-28 or later; boxscape pins to the revision current at planning time and records it. If the MCP server library cannot yet serve the extension, the plan decides how (a time-boxed spike first, per the constitution); the requirement to ship it stands.
- Skill content is English, en-US spelling, plain Markdown, with diagram examples in the boxscape file format.
- Host skills directories are conventional: Claude Code `.claude/skills/` (project) and its user-level equivalent under the home directory; the agents-standard `.agents/skills/`. The user-level directories are `~/.claude/skills` for `--host claude` and `~/.agents/skills` for `--host agents`; other hosts are added by adding a host name.
- Supporting files are text (Markdown, YAML, JSON); the render image of an example, if useful, is not shipped inside the binary unless planning shows the size is acceptable.
- A skill is updated by replacing its folder; users who want to customize copy a skill under a different name.
- Skill authoring is human/agent work; this feature builds the delivery, verification and a first complete content set, not an authoring tool.
- The ownership marker is a small file inside each installed skill folder; its exact name and format are a planning decision.
