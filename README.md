# boxscape

A Rust CLI and MCP server for creating, validating, and rendering diagrams — designed for AI agents.

Status: early scaffolding. See `.specify/memory/constitution.md` and `.specify/memory/invariants.md`.

## Layout

| Path | Purpose |
|---|---|
| `crates/boxscape-core` | Pure diagram model, validation, layout, rendering |
| `crates/boxscape-cli` | `boxscape` binary (thin adapter) |
| `crates/boxscape-mcp` | MCP server (thin adapter) |
| `schemas/` | Generated JSON Schemas (committed, drift-checked) |
| `examples/` | Sample diagrams shared by tests and docs |
| `website/` | Astro Starlight docs site |
| `specs/` | Speckit feature specs |
| `.specify/`, `.agents/` | Speckit config; agent skills |
