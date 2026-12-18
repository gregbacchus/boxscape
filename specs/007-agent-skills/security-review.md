# Security review: skills install, export and MCP URIs (T056)

Scope: `crates/boxscape-cli/src/skills_install.rs`, `skills.rs`, `crates/boxscape-core/src/skills/install.rs`, `crates/boxscape-mcp/src/skills.rs`.

## Findings

1. **Low: oversized URI echoed in MCP errors.** `skills/get`, `resources/read` and directory reads echoed the whole request URI in the error message, so a huge URI produced a huge response. Fixed: the echoed URI is cut to 120 characters (regression test `an_oversized_uri_is_not_echoed_in_full`).

## Checked, no finding

- Names and paths are validated by `SkillName` and `SkillPath` (ASCII allow-list, no `.`, `..`, empty segments, backslashes or absolute paths). Lookups run against the embedded set, never the file system, so URIs and `show` arguments cannot traverse.
- Install never follows links inside a skills folder: `read_state` uses `symlink_metadata`, a linked skill folder is refused even with `--force`, a linked `.claude` or `.agents` is refused, and `remove_any` removes a link rather than its target.
- Writes go to `.<name>.boxscape-tmp`, then rename over the old folder with a backup that is restored on failure and cleaned on the next run; leftover temp links are removed as links.
- Only boxscape-named folders are written; other folders in the skills directory are untouched.
- `HOME` and `USERPROFILE` are used only when non-empty; the user chooses the environment, so a relative value is not a trust boundary.
- Query length (1 to 200 characters), limit (1 to 20) and name length (64) bound `find_example` and `get_skill` work.

## Residual risk

A local attacker who can write inside the user's skills directory could race the check and the rename (time-of-check to time-of-use); this needs write access to the target already.
