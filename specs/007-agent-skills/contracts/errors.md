# Contract: `skills.*` error codes

A separate family from diagram diagnostics (not in the diagram catalogue); stable, never reused (INV-C2). Shape in JSON mode and over MCP: `{ "schema_version":"1", "error": { "code", "message", "hint", "path"? } }`; in CLI text mode: `error[<code>]: <message>` then `hint: <hint>` on stderr.

| Code | Exit | Meaning | Hint |
|---|---|---|---|
| `skills.not_found` | 3 | no skill with that name | Valid names: … (run `boxscape skills list`). |
| `skills.file_not_found` | 3 | the skill has no such file | Files in this skill: … |
| `skills.path_escape` | 3 | a name, file, or target path leaves its root, is absolute, uses `..` or `\`, or crosses a symlink | Use a relative path inside the skill / a real directory. |
| `skills.target_required` | 2 | install without exactly one target | Use one of `--user --host claude|agents`, `--claude <dir>`, `--agents <dir>`. |
| `skills.host_required` | 2 | `--user` without `--host` | Valid hosts: claude, agents. |
| `skills.home_unknown` | 4 | `--user` but no home directory is known | Set `HOME` (or `USERPROFILE` on Windows) or use `--claude <dir>`. |
| `skills.unmanaged` | 3 | target folder exists without a boxscape marker | Re-run with `--force` to replace it, or install under a different directory. |
| `skills.modified` | 3 | target folder was edited since install | Re-run with `--force`, or copy your edits to a differently named skill first. |
| `skills.bad_marker` | 3 | marker unreadable or names another skill | Re-run with `--force` to replace the folder. |
| `skills.not_empty` | 3 | `export` into a non-empty skill folder | Use an empty directory or `--force`. |
| `skills.example_query` | 2 | empty or over-long query, or `--limit` out of range | Give 1 to 200 characters; limit 1 to 20. |
| `skills.io` | 4 | read or write failure; message names the path and OS error | Check permissions and free space; nothing was left half-written. |

Each code has: a unit test that triggers it, a row in the generated error-code page, and an example command in the website guide.
