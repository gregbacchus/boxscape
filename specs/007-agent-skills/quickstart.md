# Quickstart: validating shipped skills end to end

Prerequisites: `cargo build --workspace`; for the website, `cd website && npm ci`.

## 1. An agent learns from the binary alone (US1, SC-001)

```sh
boxscape skills list --format json
boxscape skills show draw-diagram
boxscape skills show draw-flowchart/references/layout.md
boxscape skills examples "decision diamond yes no" --content
```
Expected: the six skills in order (`draw-diagram` first); `SKILL.md` printed verbatim; the example search ranks a flowchart decision example first; copy its content to `d.boxscape.yaml`, then:

```sh
boxscape render d.boxscape.yaml -o d.png     # exit 0, no diagnostics
```

## 2. MCP parity (US1, INV-K1, INV-K7)

Run `cargo test -p boxscape-mcp --test skills`. The scripted client checks: capability `io.modelcontextprotocol/skills` with `directoryRead: true`; `skills/list` equals `boxscape skills list --format json` names, descriptions and digests; `resources/read` bytes equal `skills show`; `resources/directory/read` lists children; `get_skill` and `find_example` equal the CLI JSON; unknown URIs return `-32602`.

## 3. Install (US3, INV-K6)

```sh
d=$(mktemp -d)
boxscape skills install --claude "$d" --dry-run     # lists 6 creates, writes nothing
boxscape skills install --claude "$d"               # creates $d/.claude/skills/<name>/ (+ .boxscape-skill.json)
boxscape skills install --claude "$d"               # all "unchanged"
echo x >> "$d/.claude/skills/draw-diagram/SKILL.md"
boxscape skills install --claude "$d"               # draw-diagram refused: skills.modified, exit 3
boxscape skills install --claude "$d" --force       # replaced
boxscape skills install --user                      # exit 2: skills.host_required
boxscape skills export "$d/plain"                   # plain folders, no marker
```

## 4. Staleness is caught (US4, SC-007)

1. In `skills/route-diagram-connectors/SKILL.md`, change a cited code `route.marker_clearance` to `route.marker_clearence`: `cargo test -p boxscape-core --test skills_content` fails naming skill, line, code.
2. Break a YAML example (misspell a property): the same suite fails naming the example.
3. Edit a generated region by hand: the drift test fails and says `cargo xtask docs`.

## 5. Quality gates and docs

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps
cargo xtask schemas && cargo xtask docs && git diff --exit-code schemas/ website/ skills/
cd website && npm run build
```

## 6. Agent trial (SC-002, not in CI)

For each specialist, give a fresh agent only the binary or MCP server and the prompt in `specs/007-agent-skills/trials.md` (written during implementation: five prompts); record errors and warnings of the first rendered diagram with and without skills installed. Results go in `trials.md`.
