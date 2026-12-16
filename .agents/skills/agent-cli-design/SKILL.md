---
name: agent-cli-design
description: Design CLI commands, flags, output, and errors for boxscape so AI agents can drive them reliably. Use when adding or changing a command, flag, output format, exit code, or error message in boxscape-cli.
---

# agent-cli-design

Read `.specify/memory/invariants.md` (INV-C2..C5, INV-I1, I3, I5) first.

## Rules
- Thin adapter over `boxscape-core`; no domain logic in the CLI.
- stdout = result only; stderr = logs/diagnostics. `--format json` on every command; JSON carries `schema_version`.
- Read input from a file argument or `-` (stdin); write to stdout or `--output <path>`.
- Never prompt; never require a TTY; colour only with explicit flag.
- Exit codes: 0 ok, 1 internal, 2 usage, 3 invalid input, 4 I/O, 5 limit exceeded (INV-C4). Document new ones before using them.
- Errors: stable `code`, `message`, `hint` (how to fix), and location. Report all validation problems in one pass.
- `--help` is written for an LLM: purpose, inputs, outputs, an example, failure modes. Include a `schema` subcommand that emits JSON Schemas.
- Use `clap` derive; flags are long-form, kebab-case, with no positional ambiguity.
- Tests: `assert_cmd` + `predicates` for exit codes and stream separation; `insta` for JSON/help snapshots. Help/reference text feeds the website (INV-Q2).
