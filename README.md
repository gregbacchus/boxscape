# boxscape

A Rust CLI and MCP server for creating, validating, and rendering diagrams — designed for AI agents.

Status: the **diagram file format** (feature 001) is implemented in `boxscape-core`: parsing, canonical writing, validation with located diagnostics, themes and the style cascade, containers and connector data. **Geometry resolution** (feature 002) is implemented too: `boxscape_core::geom::resolve` turns a valid document into exact element boxes, connector paths, hops, label boxes and marker outlines, using integer arithmetic only (thousandths of a unit, no floating point), so the result is byte-identical on every platform. **Modern built-in themes** (feature 003) are implemented as well: `boxscape/default@1` is always the first theme layer, and `boxscape/compact@1` (size), `boxscape/vivid@1` and `boxscape/night@1` (colour) are token-only overrides you stack on it (`theme: [boxscape/compact@1, boxscape/night@1]`). `route.radius` rounds connector elbows (resolved geometry gains `corners`), `boxscape_core::theme::token_listing` lets an agent discover every token, and the old `light`, `dark` and `mono` built-ins are retired (`ref.retired_theme`). Gradient fills are deferred to feature 004. The CLI and MCP frontends and rendering are not built yet. See `.specify/memory/constitution.md` and `.specify/memory/invariants.md`.

## The file format

A diagram is a `*.boxscape.yaml` file in a strict YAML subset with one canonical text form. Validation reports every problem at once, each with a stable code, a location and a hint.

```yaml
boxscape: "0.1"
title: Web application
elements:
  web:
    type: box
    text: Web server
    at: [40, 40]
    size: [120, 60]
  api:
    type: box
    shape: rounded
    text: API
    at: [240, 40]
    size: [120, 60]
connectors:
  c1:
    from: web.right
    to: api.left
```

Documentation lives in `website/` (`format/` guides and a generated `format/reference/`); runnable examples are in `examples/` and are executed by the test suite. JSON Schemas are in `schemas/`.

### Resolving geometry

`resolve(&loaded, &Limits::default())` returns `{ schema_version, geometry?, diagnostics }`. Resolution is all or nothing: on any error there is no geometry and every problem is listed. The guides under `format/` (resolving geometry, text, layout, anchors and spacing, routes and jumps, markers) and the generated `format/reference/geometry/` page document the rules; hand-derived fixtures are in `examples/geometry/`. The schema is `schemas/geometry.schema.json`. Library only for now; no command or tool exposes it yet.

### Regenerating generated files

```bash
cargo xtask schemas   # schemas/*.schema.json (CI fails on drift)
cargo xtask docs      # website/src/content/docs/format/reference/*.md
cd website && npm ci && npm run build
```

## Layout

| Path | Purpose |
|---|---|
| `crates/boxscape-core` | Pure diagram model, validation, layout, rendering |
| `crates/boxscape-cli` | `boxscape` binary (thin adapter) |
| `crates/boxscape-mcp` | MCP server (thin adapter) |
| `crates/xtask` | `cargo xtask schemas` and `cargo xtask docs` generators |
| `schemas/` | Generated JSON Schemas (committed, drift-checked) |
| `examples/` | Sample diagrams shared by tests and docs |
| `website/` | Astro Starlight docs site |
| `specs/` | Speckit feature specs |
| `.specify/`, `.agents/` | Speckit config; agent skills |

## Notices

The text measurement tables in `crates/boxscape-core/src/geom/metrics/` are derived from the advance widths of two open-licensed fonts. The fonts themselves are not distributed with boxscape; only the numbers are. Both fonts are licensed under the SIL Open Font License, Version 1.1 (<https://openfontlicense.org>).

- Inter 4.0, Copyright (c) 2016 The Inter Project Authors (<https://github.com/rsms/inter>).
- JetBrains Mono 2.304, Copyright 2020 The JetBrains Mono Project Authors (<https://github.com/JetBrains/JetBrainsMono>).

`cargo xtask metrics --fonts <dir>` regenerates the tables from the pinned font files; the checksums are in `specs/002-geometry-resolution/research.md` (R3).
