# Contract: MCP skills

Extension revision pinned: `modelcontextprotocol/ext-skills` Beta spec (`specification/beta/skills.mdx`) as read 2026-12-18; base protocol `2026-07-28`. A conformance test fixes the shapes below.

## Leniency

Clients on protocol revisions before `2026-07-28` (for example the `2025-11-25` clients used in this repository's tests) send no `_meta` on requests. The skills methods MUST NOT require `_meta`; they read only `uri` and `cursor` and always return the full result shape (`resultType`, `ttlMs`, `cacheScope`).

## Capabilities

```json
{
  "tools": {},
  "resources": {},
  "extensions": { "io.modelcontextprotocol/skills": { "directoryRead": true } }
}
```

`instructions`: see research R13.

## URIs

`skill://<name>/<path>` (no prefix segments; skill path is the single segment `<name>`). `SKILL.md` is `skill://<name>/SKILL.md`. Directory resources have no trailing slash (`skill://draw-diagram/references`) and `mimeType: "inode/directory"`.

## `skills/list`

Params: `_meta` (required by the protocol layer), optional `cursor`. Result: all skills in one page (no `nextCursor`; the set is small and must not be split).

```json
{
  "resultType": "complete",
  "ttlMs": 86400000,
  "cacheScope": "public",
  "skills": [
    {
      "uri": "skill://draw-diagram/SKILL.md",
      "frontmatter": { "name": "draw-diagram", "description": "…" },
      "resources": [
        { "uri": "skill://draw-diagram/SKILL.md", "digest": "sha256:…", "size": 6123 },
        { "uri": "skill://draw-diagram/references/layout.md", "digest": "sha256:…", "size": 3012 }
      ],
      "_meta": { "io.modelcontextprotocol.skills/boxscape-tool-version": "0.1.0" }
    }
  ]
}
```
`frontmatter` is the verbatim parsed frontmatter. `resources` is complete, sorted by path, `SKILL.md` first. Digests and sizes equal those of the CLI (`show --files`).

## `skills/get`

Params: `uri` (a `SKILL.md` URI). Result: `{ resultType, ttlMs, cacheScope, skill }` with the same `Skill` object. A URI that is not a served `SKILL.md`: `-32602` "No skill is served at <uri>".

## `resources/list` / `resources/read`

`resources/list` lists every skill file (not directories). `resources/read` returns `{ contents: [{ uri, mimeType, text }], resultType, ttlMs, cacheScope }`; `SKILL.md` has `mimeType: "text/markdown"`, `name` = frontmatter name, `description` = frontmatter description. Unserved URI: `-32602`. Text only (all shipped files are UTF-8).

## `resources/directory/read`

Params: `uri` (directory), optional `cursor`. Result: direct children as `Resource` objects (`uri`, `name`, `mimeType`), subdirectories `inode/directory`, `ttlMs`, `cacheScope`, `resultType: "complete"`. Unknown or non-directory URI: `-32602` "<uri> is not a directory resource.".

## Tool `get_skill` (fallback; read-only)

Annotations: `read_only_hint=true, destructive_hint=false, idempotent_hint=true, open_world_hint=false`.

Description (LLM-facing): "Read boxscape's built-in how-to guides ('skills') for drawing diagrams. With no arguments, lists the skills. With `name`, returns that skill's SKILL.md. With `name` and `path`, returns a supporting file (a reference or an example). Start with name `draw-diagram`. Use this when your client does not show boxscape skills as resources. Example: {\"name\":\"draw-diagram\"}."

Input schema: `{ "name"?: string, "path"?: string }`, `additionalProperties: false`; `path` without `name` is an error. Output: structured content identical to CLI JSON (`skills list`, `show` with content) plus a text content block with the raw text (INV-I5, INV-C5). Errors: structured, with codes `skills.not_found`, `skills.file_not_found`, `skills.path_escape`, each with a hint listing valid names or files.

## Tool `find_example` (read-only)

Same annotations. Description: "Find a worked boxscape example diagram by what it shows, for example 'swim lane with labeled connectors' or 'badge on a box'. Returns ranked matches (skill, path, title, tags). Set include_content to get the full YAML to adapt. Example: {\"query\":\"decision diamond\",\"include_content\":true}."

Input: `{ "query": string (required, 1 to 200 chars), "skill"?: string, "tag"?: string, "limit"?: integer 1..20 (default 5), "include_content"?: boolean (default false) }`, `additionalProperties: false`. Output: structured content identical to CLI `skills examples --format json`, plus a text block summarizing the matches (and the first match's content when `include_content`).

## Invariants

- No filesystem or network access at request time; content is embedded (INV-D2, FR-026).
- stdout carries only protocol bytes (INV-I2).
- Same bytes as the CLI for every file (INV-K1, INV-C5).
