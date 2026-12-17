# Contract: authoring a shipped skill

Normative for everything under `skills/`; each rule is enforced by the named test group (research R8).

1. **Folder and name**: `skills/<name>/SKILL.md`; `<name>` matches `^[a-z0-9]+(-[a-z0-9]+)*$`, max 64, equals frontmatter `name`. [frontmatter]
2. **Frontmatter**: first line `---`, flat block-style YAML, closing `---`. Required `name`, `description` (1 to 1024 chars; says what the skill does **and when to use it**, in the user's words). Optional `metadata` map of scalars. No other top-level keys. No `allowed-tools`. [frontmatter]
3. **Size**: `SKILL.md` under 500 lines; at most 512 files and 512 KiB per skill (MCP hard limits 512 files, 16 MiB). [size]
4. **Language**: en-US spelling (existing `spelling` test extended to `skills/`). [spelling]
5. **Diagrams**: a ` ```yaml ` fence whose first key is `boxscape:` is a diagram: zero diagnostics and canonical, unless the info string has `expect=<code>[,<code>]`, then exactly those codes. Prefer linking an example file over inlining anything over 25 lines. [examples]
6. **Example files**: `examples/*.boxscape.yaml`; leading `# title:`, `# description:`, `# tags:` comment lines (and optional `# expect:`); unique titles; findable by title. [examples, find]
7. **Commands**: ` ```sh ` fence lines starting `boxscape ` must parse against the real CLI. [cli]
8. **Tools**: ` ```json tool=<name> ` fences must validate against that MCP tool's input schema. [mcp]
9. **Diagnostic codes**: a code span `like.this` whose group is a known group must be an existing code. [codes]
10. **Links**: relative Markdown links only, must resolve to a shipped file; cross-skill links go to `../<other>/SKILL.md`. [links]
11. **Gotchas** (specialists, and `draw-diagram` for its top ones): a `## Gotchas` section of `### <mistake>` entries, each with a **Cite** line naming the diagnostic code in a code span, or `No diagnostic`; an **Avoid** paragraph (how to write it right the first time); and a **Fix** paragraph. Each entry contains the mistake as a diagram block with `expect=<code>` (or links an example file whose `# expect:` names the code) **and** the avoidance as an unmarked diagram block or a link to a clean example. A `No diagnostic` entry needs only the avoidance example. [gotchas]
12. **Generated regions**: `<!-- boxscape:generated NAME -->` to `<!-- /boxscape:generated -->` are owned by `cargo xtask docs`; never hand-edit. Names: `theme-tokens`, `hue-classes`, `limits`, `error-codes`, `element-types`. [generated]
13. **Truth**: only behavior that exists; planned features are labeled `(planned)` or omitted. Reviewed through adversarial review of each content change. [review]
14. **Reserved**: `.boxscape-skill.json` is never a shipped file name. [size]
