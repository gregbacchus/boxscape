---
name: mcp-tool-design
description: Design and implement MCP tools, resources, and prompts for boxscape so LLM clients use them correctly. Use when adding or changing anything in boxscape-mcp or its tool schemas.
---

# mcp-tool-design

Read `.specify/memory/invariants.md` (INV-C5, INV-I2, INV-I5, INV-I6, INV-S4) first.

## Rules
- A tool is a thin adapter: parse args → call `boxscape-core` → format result. No diagram logic here.
- Each tool has: a verb-first snake_case name, a description written for an LLM (when to use it, when not to, what it returns), a JSON input schema generated from Rust types (`schemars`), and a worked example.
- Set annotations honestly: `readOnlyHint`, `destructiveHint`, `idempotentHint`.
- Return structured content (JSON, with `schema_version`) plus a concise text fallback. Failures use the structured error shape (`code`, `message`, `hint`, locations) with `isError: true`; never panic or return free-text-only errors.
- Prefer a few composable tools over many narrow ones; keep inputs small (accept the diagram inline or by permitted path).
- Stdout is the protocol channel: logs go to stderr via `tracing`.
- File-path inputs are validated against allowed roots; reject traversal (INV-S4).
- Test with a scripted stdio client: initialize → list tools → call → assert on structure; also test malformed requests and parity with the CLI.
