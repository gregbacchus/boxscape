# Data Model: Shipped Agent Skills

Types live in `boxscape-core::skills` (pure, `#[non_exhaustive]` where public and growing). Wire shapes are in `contracts/`.

## Source tree (authoring)

```text
skills/
  <skill-name>/                 # folder name == frontmatter name
    SKILL.md                    # frontmatter + body, < 500 lines
    references/*.md             # detail loaded on demand
    examples/*.boxscape.yaml    # worked diagrams with metadata header
```

## Entities

### Skill
| Field | Type | Notes |
|---|---|---|
| `name` | `SkillName` newtype | `^[a-z0-9]+(-[a-z0-9]+)*$`, 1 to 64 chars; equals folder |
| `description` | `String` | 1 to 1024 chars, from frontmatter |
| `frontmatter` | ordered map of scalars | verbatim keys; `metadata` map allowed |
| `files` | `Vec<SkillFile>` | sorted by `path`; includes `SKILL.md`; at most 512 |

Identity: `name` (unique across the shipped set). Order: shipped order is alphabetical by name, except `draw-diagram` is listed first (it is the entry point); the rule is a constant in code and in `contracts/cli.md`.

### SkillFile
| Field | Type | Notes |
|---|---|---|
| `path` | `SkillPath` newtype | relative, `/` separated, no `.`/`..`/empty segments, no leading `/`, ASCII `[A-Za-z0-9._-/]` |
| `bytes` | `&'static [u8]` | embedded |
| `size` | `u64` | `bytes.len()` |
| `digest` | `Sha256Digest` | `sha256:` + 64 lowercase hex |
| `media_type` | enum | `text/markdown` (`.md`), `application/yaml` (`.yaml`, `.yml`), `application/json` (`.json`), `text/plain` otherwise |

### Example
Derived from a skill file under `examples/`.
| Field | Type | Notes |
|---|---|---|
| `skill` | `SkillName` | owner |
| `path` | `SkillPath` | e.g. `examples/decision-diamond.boxscape.yaml` |
| `title` | `String` | required, unique across all examples |
| `description` | `String` | required, one or two sentences |
| `tags` | `Vec<String>` | required, 1 to 8, lowercase `[a-z0-9-]+`, sorted, deduplicated |
| `expect` | `Vec<String>` | diagnostic codes the file must produce; empty for clean examples |

### ExampleMatch (search result)
`{ skill, path, title, description, tags, score: u32, content?: String }`.

### InstallMarker (file `.boxscape-skill.json` in an installed folder)
`{ schema_version: "1", tool: "boxscape", tool_version, skill, files: { <path>: <digest> } }`, keys sorted, pretty-printed with a trailing newline (byte-stable).

### TargetState (input to the pure planner)
Per owned skill name: `Absent | Present { marker: Option<Result<InstallMarker, MarkerError>>, files: BTreeMap<SkillPath, Sha256Digest>, symlink: bool }`, produced by the CLI from the filesystem.

### InstallPlan (output of the planner)
Per skill: `{ skill, action: Create | Update | Unchanged | Refuse(reason), write: Vec<path>, remove: Vec<path> }`. `reason` is one of `unmanaged`, `modified`, `bad_marker`, `symlink`. Rendered as the JSON in `contracts/cli.md`.

## Invariants and validation (build and test time)

- Shipped set is non-empty, names unique, each has a `SKILL.md` with valid frontmatter, `name` equals folder.
- Every `SkillPath` valid; no two paths differing only by case (portable to case-insensitive file systems).
- At most 512 files and 16 MiB per skill; soft cap 512 KiB per skill (asserted in tests).
- Every example has complete metadata; titles unique; tags lowercase.
- The marker file name (`.boxscape-skill.json`) is reserved: no shipped file may use it.

## State transitions (install, per skill)

```text
Absent ----------------------------------------> Create  -> Installed(pristine)
Installed(pristine, same version/content) -----> Unchanged
Installed(pristine, older content) ------------> Update  -> Installed(pristine)
Present(no marker | modified | bad marker) ----> Refuse   (--force => Update, replacing the folder)
Present(symlink) -----------------------------> Refuse   (never forced; skills.path_escape)
```
