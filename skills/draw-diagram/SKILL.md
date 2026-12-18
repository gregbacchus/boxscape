---
name: draw-diagram
description: Draw, validate and render diagrams with boxscape (boxes, containers, connectors) written as YAML. Use when asked to draw, sketch, diagram or visualize a process, system, architecture or flow, or to fix a boxscape diagram.
---

# Draw a diagram with boxscape

boxscape turns a YAML description into an exact, deterministic diagram. Containers can lay out their children for you (`layout: {mode: stack|flow|grid}`), or you can place everything yourself with `at`. Pick one style per container: let layout do the spacing, and reserve `at` for the few things that must sit at exact spots.

## Workflow

1. **Sketch the structure**: which things exist, which are grouped, which connect. Prefer a container with `layout` for each row, column or grid.
2. **Write the diagram** as `<name>.boxscape.yaml`.
3. **Validate and render**: `boxscape render <name>.boxscape.yaml -o <name>.png`. Errors are listed all at once with a code, a location and a hint; fix them in one pass.
4. **Look at the PNG.** Passing validation does not mean it looks right: check that text fits, connectors do not cross boxes, and labels are readable.
5. **Fix and repeat** until there are no errors and no warnings.

```sh
boxscape render web.boxscape.yaml -o web.png
boxscape skills examples "labeled connectors"
```

## Format primer

- First line `boxscape: "0.1"`, then `title`, optional `theme`, `elements`, `connectors`.
- Block-style YAML with 2-space indentation only. No anchors, aliases, tags, or merge keys. Flow style only for short coordinate pairs (`at: [40, 40]`).
- Quote strings YAML might retype: `"yes"`, `"50%"`, `"web.right + 16"`.
- Every element and connector has an id (its key): letters, digits, `_`, `-`, starting with a letter, unique across the whole diagram.
- Element types: `box` (shapes `rectangle`, `rounded`, `ellipse`, `diamond`, `cylinder`, `cylinder-horizontal`), `text`, and `container` (kinds `group`, `card`, `panel`, `lane`).
- Position with `at: [x, y]` and size with `size: [w, h]` in diagram units (Y points down). `anchor: [start, start]` says which point of the element `at` names; the default is the center.
- Connect with `from: id.anchor` and `to: id.anchor`, for example `web.right` to `api.left`. Add `labels: [{text: HTTP}]` to name a connector and `ends: {to: arrow}` to show direction (connectors have no arrowheads unless you ask).
- Color with hue classes (`class: [blue]`; hues gray, blue, indigo, violet, green, amber, rose), never hex, so a theme change recolors everything.

A complete, canonical diagram (from `examples/hello.boxscape.yaml`; read it with `boxscape skills show draw-diagram/examples/hello.boxscape.yaml`):

```yaml
boxscape: "0.1"
title: Two boxes

elements:
  a:
    type: box
    text: A
    at: [40, 40]
    anchor: [start, start]
    size: [120, 60]
  b:
    type: box
    text: B
    at: [240, 40]
    anchor: [start, start]
    size: [120, 60]

connectors:
  c1:
    from: a.right
    to: b.left
```

## Layout and sizing rules

- **Let containers lay out children.** `layout: {mode: stack, direction: row, gap: 24}` puts children in a row; `flow` wraps; `grid` uses `columns`. A container without `layout`, and the diagram root, lays children out as a row. A child with `at` leaves the flow and is placed by hand.
- **In a stack or flow, the gap grows to fit a connector label** between facing sides, so a label never gets squeezed. When you place boxes by hand you must leave that room yourself.
- **Hand placement needs a grid.** Give every box in a column the same x and every box in a row the same y; mixed offsets look sloppy and make connectors bend.
- **One size per kind.** Give all steps the same `size`; vary only when the content demands it. The default box is 160 wide with a height that fits its text.
- **Center with `"50%"`**, not arithmetic: `at: [20, "50%"]` with `anchor: [start, center]` centers a child vertically in its parent whatever its height.
- **A child's `at` is inside its parent's content box** (the container size minus padding and slot bands), not at the parent's corner. See `examples/card-layout.boxscape.yaml`.
- **Make boxes big enough for their text.** For long text use a wider box or `size: [160, fit]`; a box too small gives `layout.text_overflow`.

## Gotchas

### Boxes closer together than the arrowhead

**Cite:** `route.marker_clearance`. **Avoid:** keep at least 40 units between boxes joined by a connector, and 80 or more when the connector has a label (in a stack or flow container the gap grows for you). **Fix:** move the boxes apart.

Here the boxes are 5 units apart but the arrowhead is 8 long, so it does not fit on the line:

```yaml expect=route.marker_clearance
boxscape: "0.1"
title: Boxes too close

elements:
  a:
    type: box
    text: A
    at: [0, 0]
    anchor: [start, start]
    size: [100, 60]
  b:
    type: box
    text: B
    at: [105, 0]
    anchor: [start, start]
    size: [100, 60]

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
```

With 80 units between them the connector has room for its marker and a label:

```yaml
boxscape: "0.1"
title: Boxes with room

elements:
  a:
    type: box
    text: A
    at: [0, 0]
    anchor: [start, start]
    size: [100, 60]
  b:
    type: box
    text: B
    at: [180, 0]
    anchor: [start, start]
    size: [100, 60]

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
    at: [40, 40]
    anchor: [start, start]
    size: [b.width, 60]
  b:
    type: box
    text: B
    at: [240, 40]
    anchor: [start, start]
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
    at: [40, 40]
    anchor: [start, start]
    size: [120, 60]
  b:
    type: box
    text: B
    at: [240, 40]
    anchor: [start, start]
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
    at: [40, 40]
    anchor: [start, start]
    size: [120, 60]
  b:
    type: box
    text: B
    at: [240, 40]
    anchor: [start, start]
    size: [120, 60]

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
    at: [40, 40]
    anchor: [start, start]
    size: [120, 60]
  b:
    type: box
    text: B
    at: [240, 40]
    anchor: [start, start]
    size: [120, 60]

connectors:
  c1:
    from: a.right
    to: b.left
```

## Where to go next

Use `boxscape skills list` to see every skill. Specialists add depth for flowcharts, swim lanes, layered architecture, connector routing and text fitting, each with worked examples and gotchas.
