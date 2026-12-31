---
name: draw-diagram
description: Draw, validate and render diagrams with boxscape (boxes, containers, connectors) written as YAML, with cloud and UI icons, callouts, numbered markers and a legend. Use when asked to draw, annotate, sketch, diagram or visualize a process, system, architecture or flow, or to fix a boxscape diagram. Start here; it links to specialist skills for flowcharts, swim lanes, architecture, tables and ERDs, sequence diagrams, connector routing and text fitting.
---

# Draw a diagram with boxscape

boxscape turns a YAML description into an exact, deterministic diagram. Containers lay out their children for you (`layout: {mode: stack|flow|grid}`), or you can place things yourself with `at`. Let layout do the spacing, and reserve `at` for the few things that must sit at exact spots.

## Workflow

1. **Sketch the structure**: what exists, what is grouped, what connects. Prefer a container with `layout` for each row, column or grid.
2. **Write the diagram** as `<name>.boxscape.yaml`, starting minimal (see the example below) and adding one setting at a time.
3. **Validate and render**: `boxscape render <name>.boxscape.yaml -o <name>.png`. Problems are listed all at once as JSON on stderr: a `code`, a `location`, a `message` and usually a `hint`. Errors (exit 3) stop the render; warnings (exit 0) still produce the picture but mean something is wrong. Fix diagram errors in one pass. If the report includes `render.png_encode`, report the failure with the diagram and Boxscape version. The report still includes earlier warnings.
4. **Look at the PNG.** Passing validation does not mean it looks right: check that text fits, connectors do not cross boxes, labels are readable and nothing overlaps. Some mistakes give no diagnostic at all.
5. **Fix and repeat** until there are no errors, no warnings and the picture reads well.

```sh
boxscape render web.boxscape.yaml -o web.png
boxscape skills examples "labeled connectors"
```

For large diagrams, add `--format json` alongside `-o` to return dimensions and a path without base64 image data. If `limit.work` occurs on a dense diagram, separate overlapping routes, reduce crossings or split it into smaller views.

Over MCP the same loop is the `render_png` tool (inline YAML in, PNG and diagnostics out). To find a worked example, call `find_example`:

```json tool=find_example
{"query": "decision diamond", "include_content": true}
```

More detail: [references/workflow.md](references/workflow.md).

## Pick the right skill

| You are drawing | Read |
|---|---|
| Process, decisions, loops | `draw-flowchart` |
| Who does what, handoffs between teams or systems | `draw-swimlane-diagram` |
| Tiers, regions, networks, services, ownership | `draw-architecture-diagram` |
| Tables, database schemas, entity relationships (ERD) | `draw-erd` |
| Connectors that cross boxes, overlap or look wrong; labels and markers | `route-diagram-connectors` |
| Clipped text, wrong box sizes, captions, badges | `fit-diagram-text` |

Read one with `boxscape skills show <name>` (or `get_skill` over MCP). To keep them in a project or your home folder for your agent host, run `boxscape skills install --claude .`, `--agents .` or `--user --host claude`.

## Format primer

The full tables (element types, hue classes, theme tokens, limits, every diagnostic code) are in [references/format-primer.md](references/format-primer.md).

- First line `boxscape: "0.1"`, then `title`, optional `theme`, `elements`, `connectors`, `callouts`, `markers`, `legend`.
- Block-style YAML with 2-space indentation only. No anchors, aliases, tags, merge keys or folded scalars. Flow style only for 2 to 4 short scalars (`at: [40, 40]`, `class: [muted, small]`); a single class or a list of maps is written in block style (`class:` then `- blue`).
- Quote strings YAML might retype: `"yes"`, `"50%"`. Scalars are never implicitly typed.
- Every element and connector has an id (its key): letters, digits, `_`, `-`, starting with a letter, unique across the whole diagram.
- Element types: `box` (shapes `rectangle`, `rounded`, `ellipse`, `diamond`, `cylinder`, `cylinder-horizontal`), `text`, `table`, `entity` (see `draw-erd`), and `container` (kinds `group`, `card`, `panel`, `lane`).
- Start with no position and no size: containers (and the root) lay children out, and boxes size to their text. Add `size: [w, h]` or `at: [x, y]` (diagram units, Y points down) only when the diagram needs them. `at` names the element's center unless `anchor` says otherwise; add `anchor` only when you want a corner or edge at that point.
- Values can be numbers, percentages (`"50%"`), `fit`, `fill`, or a reference with one offset (`"web.right + 16"`).
- Connect with `from: id.side` and `to: id.side` (`top`, `right`, `bottom`, `left`; the id is the global id even when the element is nested). Add `labels` (a list of `text`) to name a connector and `ends: {to: arrow}` as a block to show direction; connectors have no arrowheads unless you ask.
- Color with hue classes (`gray`, `blue`, `indigo`, `violet`, `green`, `amber`, `rose`), never hex, so a theme change recolors everything. Themes are a `theme:` list; the default is always applied first.
- Anything computed (positions, sizes) is never stored in the file; boxscape resolves geometry all at once, so any error means no picture and a full list of problems.

A complete, canonical diagram (from `examples/hello.boxscape.yaml`; read it with `boxscape skills show draw-diagram/examples/hello.boxscape.yaml`). It sets nothing it does not need: the root lays the boxes out in a row, each box takes its default size, and the label makes room for itself.

```yaml
boxscape: "0.1"
title: Two boxes

elements:
  a:
    type: box
    text: A
  b:
    type: box
    text: B

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
    labels:
      - text: calls
```

## Callouts

Show a cloud service or a person as `type: icon` with `icon: library:name` and a short `text` caption. Libraries: `ai` (agentic systems: `ai:agent`, `ai:sub-agent`, `ai:orchestrator`, `ai:llm`, `ai:tool`, `ai:mcp-server`, `ai:memory`, `ai:vector-store`, `ai:guardrail`, `ai:human-approval`), `file` (file types: `file:pdf`, `file:rust`, `file:typescript`), `aws` (`aws:aws-lambda`), `azure` (includes Entra: `azure:entra-managed-identities`), `gcp` (`gcp:cloud-run`), `k8s` (`k8s:pod`), `lucide` (general UI: `lucide:user`, `lucide:database`). Company and product logos are `brand:<name>` and must be installed: if you get `icon.pack_not_installed`, ask the user before running `boxscape icons install brands` (MCP: `install_brand_icons`), a 20 MB download. Do not guess names: run `boxscape icons search <words>` (MCP: `find_icon`). To mark a box, container or table, add `icon:` beside its `text` or title; do not add a separate icon element for that.

For art no icon covers, use `type: svg` with a `source:` mapping holding `inline: |` (the SVG) or `file: ./art.svg` (CLI only). Give it a `viewBox`, use shapes only (no text, scripts, links, filters or dashes), name connection points under `anchors:` as `name: [x, y]` in viewBox units, and connect to them by element id and anchor name (`server.status`).

Put explanations in `callouts:`, not in extra boxes. Give each a `target` (`api`, `api.top`, `orders.rows.id`, a connector id, `query@0.25`) and leave `at` out: it is placed where it covers nothing, and nothing else moves. Add `at: [x, y]` only if the picture shows you need it. Keep the text to a sentence. The default look (light fill, accent bar, dashed lead-line) needs no styling; a hue class colors fill, bar and lead-line.

```yaml
boxscape: "0.1"
title: A note on a box

elements:
  queue:
    type: box
    text: Job queue

callouts:
  drain:
    text: Drained by four workers
    target: queue
```

If more than three or four notes would crowd the picture, number them: give each `marker: "1"`, `"2"`, and add a legend. The notes move into a list and badges sit on their targets. To put the same number on a second spot, add it under `markers:` (`label: "1"`, `target: client`).

```yaml
boxscape: "0.1"
title: Numbered notes

elements:
  queue:
    type: box
    text: Job queue

callouts:
  drain:
    text: Drained by four workers
    marker: "1"
    target: queue

legend:
  title: Notes
```

## Themes and styling

- `boxscape/default@1` is always applied first, so listing it or omitting it gives the same result. Later entries override it: `boxscape/compact@1` (spacing, radii, type), `boxscape/vivid@1` and `boxscape/night@1` (colors only). `light`, `dark` and `mono` are retired (`ref.retired_theme`).
- Style through themes, classes and `styles:` rules (`select`, `set`), not on every element. Tokens look like `$color.line` or `$space.2`; the list is in the format primer.
- `route.radius` (a style property) rounds connector bends.

## Layout and sizing rules

- **Let containers lay out children.** `layout: {mode: stack, direction: row, gap: 24}` puts children in a row; `flow` wraps; `grid` uses `columns`. A container without `layout`, and the diagram root, lays children out as a row. A child with `at` leaves the flow and is placed by hand. See [references/layout.md](references/layout.md) and `examples/card-layout.boxscape.yaml`.
- **In a stack or flow, the gap grows to fit a connector label** between facing sides, so a label never gets squeezed. When you place boxes by hand you must leave that room yourself.
- **Hand placement needs a grid.** Give every box in a column the same x and every box in a row the same y; mixed offsets look sloppy and make connectors bend.
- **One size per kind.** Give all steps the same `size`; vary only when the content demands it. The default box is 160 wide with a height that fits its text.
- **Center with `"50%"`**, not arithmetic: `at: ["50%", "50%"]` centers a child in its parent whatever its size (the default anchor is the center).
- **A child's `at` is inside its parent's content box** (the container size minus padding and slot bands), not at the parent's corner.
- **Make boxes big enough for their text.** For long text use a wider box or `size: [160, fit]`; a box too small gives `layout.text_overflow` (see `fit-diagram-text`).
- **Spacing scale**: 24 to 32 between related boxes in a container, 48 to 64 between boxes joined by connectors, at least 80 where a connector carries a label and you place by hand.

## Gotchas

### Boxes closer together than the arrowhead

**Cite:** `route.marker_clearance`. **Avoid:** leave the gap to the layout (the default is roomy and grows for labels) instead of forcing a small one. **Fix:** remove the small `gap`.

A row with a 5-unit gap is shorter than the 8-unit arrowhead, so it does not fit on the line:

```yaml expect=route.marker_clearance
boxscape: "0.1"
title: Boxes too close

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 5
    children:
      a:
        type: box
        text: A
      b:
        type: box
        text: B

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
```

Without the `gap`, the row uses its default spacing and the connector has room for its marker and label:

```yaml
boxscape: "0.1"
title: Boxes with room

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
    children:
      a:
        type: box
        text: A
      b:
        type: box
        text: B

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
    labels:
      - text: HTTP
```

### Two relative values that depend on each other

**Cite:** `value.cycle`. **Avoid:** give at least one of two linked sizes or positions a fixed number. **Fix:** replace one reference with a number.

```yaml expect=value.cycle
boxscape: "0.1"
title: Sizes that chase each other

elements:
  a:
    type: box
    text: A
    size: [b.width, 60]
  b:
    type: box
    text: B
    size: [a.width, 60]
```

Give one of them a number and let the other follow it:

```yaml
boxscape: "0.1"
title: One size leads

elements:
  a:
    type: box
    text: A
    size: [120, 60]
  b:
    type: box
    text: B
    size: [a.width, 60]
```

### A misspelled anchor name

**Cite:** `ref.unknown_anchor`. **Avoid:** use `top`, `right`, `bottom`, `left` (and the corners on rectangles) after the dot. **Fix:** use the anchors listed in the hint.

```yaml expect=ref.unknown_anchor
boxscape: "0.1"
title: Typo in an anchor

elements:
  a:
    type: box
    text: A
  b:
    type: box
    text: B

connectors:
  c1:
    from: a.rigth
    to: b.left
```

The same connector with the anchor spelled `right`:

```yaml
boxscape: "0.1"
title: Anchor spelled correctly

elements:
  a:
    type: box
    text: A
  b:
    type: box
    text: B

connectors:
  c1:
    from: a.right
    to: b.left
```

### A misspelled property

**Cite:** `schema.unknown_property`. **Avoid:** copy property names from the examples (`size`, `at`, `anchor`, `text`, `class`); an unknown property is an error and the hint suggests the nearest valid name. **Fix:** use the name in the hint.

```yaml expect=schema.unknown_property
boxscape: "0.1"
title: Misspelled property

elements:
  a:
    type: box
    text: A
    sizee: [120, 60]
```

The same box with the property spelled `size`:

```yaml
boxscape: "0.1"
title: Property spelled correctly

elements:
  a:
    type: box
    text: A
    size: [120, 60]
```

### A percentage inside a container that fits its content

**Cite:** `layout.cycle`. **Avoid:** a container with no `size` takes its size from its children, so a child cannot be a percentage of it; give the container or the child a fixed size. **Fix:** set a number on one side (see `draw-architecture-diagram`).

```yaml expect=layout.cycle
boxscape: "0.1"
title: Percent size inside a fit container

elements:
  group:
    type: container
    children:
      half:
        type: box
        text: Half
        size: [50%, 60]
```

A fixed-size container gives the percentage something to measure:

```yaml
boxscape: "0.1"
title: Fixed container with a percent child

elements:
  group:
    type: container
    size: [400, 120]
    children:
      half:
        type: box
        text: Half
        size: [50%, 60]
```

### Hand-placed boxes that drift off the grid

**Cite:** No diagnostic. **Avoid:** nothing warns when boxes in a row sit at y 40, 43 and 38, but every connector between them bends and the diagram looks careless. Prefer a container with `layout`, which aligns for you; when you must place by hand, reuse one x per column and one y per row. See [references/layout.md](references/layout.md).

```yaml
boxscape: "0.1"
title: Boxes on one row

elements:
  a:
    type: box
    text: A
    at: [100, 60]
  b:
    type: box
    text: B
    at: [300, 60]
  c:
    type: box
    text: C
    at: [500, 60]
```

More gotchas, with the diagnostic that reveals each, are in the specialist skills; [references/gotchas.md](references/gotchas.md) indexes them.

## Where to go next

Use `boxscape skills list` to see every skill. Find a worked example by what it shows with `boxscape skills examples "<words>"`.
