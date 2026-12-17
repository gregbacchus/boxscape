---
name: draw-diagram
description: Draw, validate and render diagrams with boxscape (boxes, containers, connectors) written as YAML. Use when asked to draw, sketch, diagram or visualize a process, system, architecture or flow, or to fix a boxscape diagram.
---

# Draw a diagram with boxscape

boxscape turns a YAML description into an exact, deterministic diagram. There is no auto-layout: **you choose every position and size**, so planning a grid before writing is what makes a diagram good.

## Workflow

1. **Plan the grid** on paper: columns and rows, one box size per kind of thing, gaps of at least 40 units between boxes and 80 where a connector carries a label.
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
- Connect with `from: id.anchor` and `to: id.anchor`, for example `web.right` to `api.left`. Add `labels: [{text: HTTP}]` to name a connector.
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

- **Use a grid.** Pick one x for every box in a column and one y for every box in a row; mixed offsets look sloppy and make connectors bend.
- **One size per kind.** Give all steps the same `size`; vary only when the content demands it.
- **Center with `"50%"`**, not arithmetic: `at: [20, "50%"]` with `anchor: [start, center]` centers a child vertically in its parent whatever its height.
- **A child's `at` is inside its parent's content box**, not at the parent's corner. See `examples/card-layout.boxscape.yaml`.
- **Leave room for connector labels.** Text on a connector needs a straight stretch about as long as the label plus 24 units; a gap shorter than that squeezes the label against the markers (`route.marker_clearance`).
- **Make boxes big enough for their text.** Default box width is 160. For long text use a wider box or `size: [160, fit]` for automatic height; a box too small gives `layout.text_overflow`.

## Gotchas

### Connector label with no room

**Cite:** `route.marker_clearance`. **Avoid:** place boxes at least 80 units apart whenever the connector between them has a label. **Fix:** move the boxes apart or shorten the label.

### Two relative values that depend on each other

**Cite:** `value.cycle`. **Avoid:** give at least one of two linked sizes or positions a fixed number. **Fix:** replace one reference with a number.

### A misspelled anchor name

**Cite:** `ref.unknown_anchor`. **Avoid:** use `top`, `right`, `bottom`, `left` (and the corners on rectangles) after the dot. **Fix:** use the anchors listed in the hint.

## Where to go next

Use `boxscape skills list` to see every skill. Specialists add depth for flowcharts, swim lanes, layered architecture, connector routing and text fitting, each with worked examples and gotchas.
