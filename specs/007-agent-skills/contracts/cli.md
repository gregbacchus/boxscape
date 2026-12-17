# Contract: CLI `boxscape skills`

Global rules (INV-I1, I3, I5): stdout is the result only; logs and human diagnostics go to stderr; no prompts; no color unless asked. Every subcommand accepts `--format text|json` (default `text`; `show` default is raw file content, its `text` format). JSON output carries `"schema_version": "1"` (INV-C3). Errors follow `contracts/errors.md`. Exit codes: `0` ok, `2` usage, `3` unknown skill, file, or refusal, `4` I/O failure.

## `boxscape skills list [--format text|json]`

Text: one line per skill, `<name>: <description>`, in shipped order.

```json
{
  "schema_version": "1",
  "skills": [
    { "name": "draw-diagram", "description": "…", "files": 7, "examples": 2 }
  ]
}
```

## `boxscape skills show <name>[/<file>] [--files] [--format text|json]`

- `show draw-diagram` prints `SKILL.md` verbatim (bytes identical to the embedded file).
- `show draw-diagram/references/layout.md` prints that file.
- `--files` prints the file list instead: text is one `path<TAB>size<TAB>digest` per line; JSON:

```json
{ "schema_version": "1", "name": "draw-diagram",
  "files": [ { "path": "SKILL.md", "size": 6123, "digest": "sha256:…", "media_type": "text/markdown" } ] }
```
- `--format json` without `--files` wraps the content: `{ "schema_version":"1", "name", "path", "media_type", "content" }`.
- Unknown name: `skills.not_found` (exit 3), hint lists valid names. Unknown file: `skills.file_not_found` (exit 3), hint lists the skill's files. A `<file>` containing `..`, a leading `/`, or `\` is `skills.path_escape` (exit 3).

## `boxscape skills examples <query> [--skill <name>] [--tag <tag>] [--limit <n>] [--content] [--format text|json]`

Parity with MCP `find_example` (INV-C5): same ranking, same defaults (`--limit` 5, max 20), `--content` is `include_content`.

```json
{
  "schema_version": "1",
  "query": "decision diamond",
  "matches": [
    { "skill": "draw-flowchart", "path": "examples/decision-diamond.boxscape.yaml",
      "title": "Decision diamond with yes/no branches", "description": "…",
      "tags": ["decision", "diamond", "flowchart", "labels"], "score": 14, "content": "…(only with --content)" }
  ],
  "hint": null
}
```
No match: `"matches": []`, `"hint"` is a string listing available tags (exit 0). Text format: `<score> <skill>/<path> <title>` per line, content (if requested) after a `---` line.

## `boxscape skills export <dir> [--skill <name>…] [--force] [--dry-run] [--format text|json]`

Writes `<dir>/<skill>/…` for every (or selected) skill: the exact embedded bytes, **no marker**. `<dir>` is created if its parent exists. A non-empty `<dir>/<skill>` is refused without `--force` (`skills.not_empty`).

## `boxscape skills install (--user --host claude|agents | --claude <dir> | --agents <dir>) [--skill <name>…] [--force] [--dry-run] [--format text|json]`

Exactly one target group is required, else usage error (exit 2) listing the targets (`skills.target_required`); `--user` without `--host` is `skills.host_required` (exit 2). Target roots: see research R11. Install semantics: research R6 (marker, pristine detection, atomic replace, `--force`, `--dry-run`).

Result JSON (same shape for export, with `"marker": false`):

```json
{
  "schema_version": "1",
  "target": "/home/me/proj/.claude/skills",
  "dry_run": false,
  "tool_version": "0.1.0",
  "skills": [
    { "name": "draw-diagram", "action": "create", "files_written": 7, "files_removed": 0 },
    { "name": "draw-flowchart", "action": "unchanged", "files_written": 0, "files_removed": 0 },
    { "name": "fit-diagram-text", "action": "refuse", "reason": "modified",
      "hint": "Re-run with --force to replace it, or copy your edits under another skill name first." }
  ]
}
```
Exit `3` if any skill is refused (the others are still installed unless `--dry-run`; the refusal is reported per skill); exit `0` if every skill is `create`, `update`, or `unchanged`. `--dry-run` writes nothing and reports the actions that would happen. Output order is shipped order (INV-D1).

## Help text

`boxscape skills --help` and each subcommand's `--help` are written for an LLM reader (when to use, inputs, example, failure modes) and feed the generated website reference. `boxscape --help` and `boxscape render --help` end with: "New to boxscape? Run `boxscape skills show draw-diagram`."
