# boxscape

A Rust CLI and MCP server for creating, validating, and rendering diagrams — designed for AI agents.

Boxscape parses diagram YAML, resolves geometry and renders PNGs. The default is `boxscape/default@1`, with pastel fills, a muted indigo accent, and slate connectors. Panel titles and subtitles share a compact heading with space above the panel content. The `compact@1`, `vivid@1` and `night@1` overrides adjust spacing or color. The format is in development, so built-in themes change in place at `@1`. Gradient fills are planned.

## Install

```sh
# Linux and macOS
curl -fsSL https://gregbacchus.github.io/boxscape/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://gregbacchus.github.io/boxscape/install.ps1 | iex
```

Set `BOXSCAPE_VERSION` or `BOXSCAPE_INSTALL_DIR` to pick a release or directory. Pushing a version tag such as `v0.3.2` builds the binaries for GitHub Releases and publishes the website from that tag. Branch pushes to `main` run code checks.

## Render a PNG

```sh
cargo run -p boxscape-cli -- render examples/themes/services.boxscape.yaml -o services.png
```

Use `--default-theme` to replace the authored theme list while retaining explicit styles and document tokens. Input can be a path or `-` for stdin. Relative theme paths resolve inside the input file’s directory. Omit `-o` to stream PNG bytes, or use `--format json` for versioned dimensions and either the output path or base64 PNG. Warnings and diagnostics go to stderr. Exit codes are 0 for success, 2 for usage, 3 for diagram or PNG encoder errors, 4 for I/O (`io.file`) and 5 for limits (`limit.work` or the relevant input limit). PNGs are limited to 16,384 pixels per axis and 16,777,216 pixels overall. A PNG encoder failure returns `render.png_encode` with any earlier warnings. End markers follow the angle of diagonal straight connectors.

For large diagrams, use `boxscape render FILE -o diagram.png --format json` to get dimensions without sending the PNG as base64. Rendering reuses the clip for consecutive children with the same visible region and updates label gaps locally. Dense crossings and overlapping routes can still exhaust `limit.work`. Separate crowded routes or split the diagram. The MCP server renders one image at a time on a dedicated worker so it can handle other requests during a render.

The MCP server exposes the same renderer as `render_png` for inline YAML. See the [snapshot review instructions](examples/README.md#visual-snapshots) and the [default-theme PNGs](crates/boxscape-cli/tests/snapshots/default/).

Geometry resolution reports `resolve.overflow` at `canvas` if a fixed or automatic canvas exceeds the geometry range of ±1,000,000 diagram units. The raster limits above apply when rendering PNGs.

## The file format

A diagram is a `*.boxscape.yaml` file in a strict YAML subset with one canonical text form. Validation reports every problem at once, each with a stable code, a location and a hint.

```yaml
boxscape: "0.1"
title: Web application
elements:
  web:
    type: box
    text: Web server
  api:
    type: box
    shape: rounded
    text: API
connectors:
  c1:
    from: web.right
    to: api.left
    labels:
      - text: HTTP
```

The root lays the boxes out in a row and widens the gap to fit the connector label, so nothing needs a position or size. Add `at` or `size` only where you want an exact spot or size. `at` places an element by its **anchor**; the default `anchor: [center, center]` puts the element's center there (use `anchor: [start, start]` for its top-left corner). A box with no `size` is 160 wide (the `size.box.width` token) and as tall as its text, and is blue (white on a container that has a color class). A container with no `size` wraps its content, including children at negative coordinates, so you can keep adding elements in any direction without editing the others. See [Placing elements](website/src/content/docs/format/placing-elements.mdx).

A `box` can carry a `badge` (`badge: "3"`): a small pill centered on its top-right outline point, styled by the theme, that never changes the box's size and that connectors ending there stop at. A box's `text` can also be a map from position to text (`text: {top-left: Title, bottom: Caption}`), and `size: fit` makes room for every text. See [Badges and text zones](website/src/content/docs/format/badges-and-text-zones.mdx).

Documentation lives in `website/` (`format/` guides and a generated `format/reference/`); runnable examples are in `examples/` and are executed by the test suite. JSON Schemas are in `schemas/`.

### Tables and entity diagrams

`table` and `entity` elements size themselves from their text. Connectors attach to rows (`orders.rows.customer_id`) and state cardinality, drawn as crow's foot or, with `notation: uml`, as multiplicities. See the [example](examples/erd/shop.boxscape.yaml).

### Callouts

`type: icon` draws a named icon with an optional caption: `ai:agent`, `icon: aws:aws-lambda`, `azure:entra-managed-identities`, `gcp:cloud-run`, `k8s:pod`, `file:pdf` or `lucide:globe`. The icons are built in and belong to their owners; see [the notice](crates/boxscape-core/icons/NOTICE.md). `icon:` on a box, container, table or entity puts it before the text or title. `type: sequence` draws sequence diagrams from participants and ordered messages, with activations, fragments, notes and icons; see the [sequence example](examples/sequence.boxscape.yaml). `type: svg` draws your own art, inline or from a `./` file, with named anchors for connectors; see the [custom SVG example](examples/svg/custom-art.boxscape.yaml). Brand logos (`brand:github`) are installed once with `boxscape icons install brands`. Find names with `boxscape icons search <words>` or the MCP `find_icon` tool. See the [icons](examples/icons.boxscape.yaml) and [icons on elements](examples/icons-on-elements.boxscape.yaml) examples.

`callouts` are notes in free space with a lead-line to an element, row, connector or point. Give a `target` and no position and boxscape places each one where it covers nothing; adding one never moves anything else. Number the notes (`marker: "1"`) and add a `legend:` to move them into a list with badges on the diagram. See the [callouts](examples/callouts/service.boxscape.yaml) and [legend](examples/callouts/legend.boxscape.yaml) examples.

```yaml
connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```

### Agent skills

boxscape ships skills that teach an agent to draw diagrams, embedded in the binary: `draw-diagram` (start here), `draw-flowchart`, `draw-swimlane-diagram`, `draw-architecture-diagram`, `draw-erd`, `draw-sequence-diagram`, `route-diagram-connectors` and `fit-diagram-text`.

```sh
boxscape skills list                         # names and descriptions
boxscape skills show draw-diagram            # read a skill (or <name>/<file>)
boxscape skills examples "decision diamond"  # find an example by what it shows
boxscape skills install --user --host claude # or --claude <dir>, --agents <dir>
boxscape skills export ./skills-out          # plain folders, no marker
```

The MCP server serves the same skills through the `io.modelcontextprotocol/skills` extension, with the `get_skill` and `find_example` tools for clients without it. See the [guide](website/src/content/docs/skills/index.mdx); the skill sources are in `skills/`.

### Resolving geometry

`resolve(&loaded, &Limits::default())` returns `{ schema_version, geometry?, diagnostics }`. Resolution is all or nothing: on any error there is no geometry and every problem is listed. The guides under `format/` (resolving geometry, text, layout, anchors and spacing, routes and jumps, markers) and the generated `format/reference/geometry/` page document the rules; hand-derived fixtures are in `examples/geometry/`. The schema is `schemas/geometry.schema.json`. Library only for now; no command or tool exposes it yet.

### Building and testing on a desktop

Run Cargo from this checkout so it reads `.cargo/config.toml`. The workspace defaults to two parallel build jobs and two test threads. The test profile keeps line numbers for backtraces and omits full debug symbols to reduce linker memory and disk use. Explicit Cargo job settings and `RUST_TEST_THREADS` can override these defaults.

For a hard memory ceiling on Linux with a systemd user session and cgroup v2, run the build or test in a separate scope. If it reaches the ceiling, the build can fail inside the scope.

```sh
systemd-run --user --scope -p MemoryHigh=2G -p MemoryMax=3G -p MemorySwapMax=0 -p CPUQuota=200% cargo test --workspace --all-features
```

### Regenerating generated files

```bash
cargo xtask schemas   # schemas/*.schema.json (CI fails on drift)
cargo xtask docs      # website/src/content/docs/format/reference/*.md, the skills reference, skill tables
cd website && npm ci && npm run build
```

## Layout

| Path | Purpose |
|---|---|
| `crates/boxscape-core` | Pure diagram model, validation, layout, rendering |
| `crates/boxscape-cli` | `boxscape` binary (thin adapter) |
| `crates/boxscape-mcp` | MCP server (thin adapter) |
| `crates/xtask` | `cargo xtask schemas` and `cargo xtask docs` generators |
| `skills/` | Shipped agent skills, embedded in the binary |
| `schemas/` | Generated JSON Schemas (committed, drift-checked) |
| `examples/` | Sample diagrams shared by tests and docs |
| `website/` | Astro Starlight docs site |
| `specs/` | Speckit feature specs |
| `.specify/`, `.agents/` | Speckit config; agent skills |

## Notices

The text measurement tables in `crates/boxscape-core/src/geom/metrics/` are derived from the advance widths of two open-licensed fonts. The PNG renderer embeds the same font files, with license notices in `crates/boxscape-core/fonts/`. Both fonts are licensed under the SIL Open Font License, Version 1.1 (<https://openfontlicense.org>).

- Inter 4.0, Copyright (c) 2016 The Inter Project Authors (<https://github.com/rsms/inter>).
- JetBrains Mono 2.304, Copyright 2020 The JetBrains Mono Project Authors (<https://github.com/JetBrains/JetBrainsMono>).

`cargo xtask metrics --fonts <dir>` regenerates the tables from the pinned font files; the checksums are in `specs/002-geometry-resolution/research.md` (R3).
