---
name: draw-flowchart
description: Draw flowcharts with boxscape - processes, decisions with yes/no branches, loops and retries - laid out so labels, arrows and diamonds fit. Use when asked for a flowchart, process diagram, decision tree, algorithm or workflow with branching.
---

# Draw a flowchart

Read `draw-diagram` first for the write, render, look, fix loop and the format basics. This skill covers what is specific to flowcharts: shapes, reading direction, branches, loops and the mistakes that make branches ugly.

## Choose the shapes

- **Start and end**: `shape: rounded`.
- **Step**: the default rectangle. Keep step text to a few words.
- **Decision**: `shape: diamond`, text ending in `?`. Its text sits in the middle half of the shape (see Gotchas), so give it a width of 160 for a short phrase and about 200 for a one-word label.
- **Data store**: `shape: cylinder` (give it a `size`); **queue**: `cylinder-horizontal`.
- Color sparingly with hue classes (`class:` list with one hue such as `green` for success, `rose` for failure) so the meaning is in the color and the label.

## Lay out the main path first

1. Put the main path in one stack: `direction: row` for short flows (up to about five steps), `direction: column` for longer ones. Use `gap: 48` to `64` and `align: center`.
2. Read in one direction only: left to right, or top to bottom. Never let the main path turn back.
3. A decision continues the main path on one side (label it `yes`) and leaves the other side (`no`) for the exception.
4. Place exception boxes after the main path is right (see [decision-side-branch](examples/decision-side-branch.boxscape.yaml)): `at` with a relative value such as `"valid.right + 80"` and `anchor: [start, center]`, so the box's left edge sits 80 units from the diamond and its center lines up with the diamond.

Worked examples (find more with `boxscape skills examples flowchart`):

| Need | Example |
|---|---|
| Steps in one row | [linear-process](examples/linear-process.boxscape.yaml) |
| Decision, main path down, exception to the side | [decision-side-branch](examples/decision-side-branch.boxscape.yaml) |
| Decision in a row, exception underneath | [decision-row](examples/decision-row.boxscape.yaml) |
| Retry or loop back | [retry-loop](examples/retry-loop.boxscape.yaml) |
| Shortcut past a step | [skip-a-step](examples/skip-a-step.boxscape.yaml) |
| Two exits from one side | [two-exits-one-side](examples/two-exits-one-side.boxscape.yaml) |

## Connectors

- Join facing sides (`a.right` to `b.left`) along the main path. Add `ends: {to: arrow}` as a block (`ends:` then `to: arrow`) so every edge shows its direction.
- Label only branches (`yes`, `no`, a condition). In a stack the gap grows to fit the label; when you place boxes by hand leave at least the label width plus 40.
- A loop or shortcut leaves a top or bottom side and enters the same kind of side, so the route runs outside the row ([retry-loop](examples/retry-loop.boxscape.yaml), [skip-a-step](examples/skip-a-step.boxscape.yaml)). Deeper routing: `route-diagram-connectors`.
- Several connectors on the same side are spaced evenly by themselves. Do not pin them to one point unless you want them to merge.

## Check before you finish

Render, then look for: text clipped in diamonds, labels touching an arrowhead, a line passing through a box, two lines running on top of each other. The Gotchas below name the warning each one raises.

## Gotchas

### Boxes placed closer together than an arrowhead

**Cite:** `route.marker_clearance`. **Avoid:** do not set a small `gap`; the default spacing is roomy and grows to fit labels. Use 48 to 64 between flowchart boxes. **Fix:** remove the small `gap` or raise it.

```yaml expect=route.marker_clearance
boxscape: "0.1"
title: Gap smaller than the arrowhead

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 6
    children:
      a:
        type: box
        text: Draft
      b:
        type: box
        text: Review

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
```

With a normal gap the arrow and any label fit:

```yaml
boxscape: "0.1"
title: Gap with room

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 56
    children:
      a:
        type: box
        text: Draft
      b:
        type: box
        text: Review

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
    labels:
      - text: submit
```

### A shortcut that cuts through a step

**Cite:** `route.crosses_element`. **Avoid:** when a connector skips over boxes in the same row or column, leave from and enter a top or bottom side so the route goes around them. **Fix:** change the sides.

```yaml expect=route.crosses_element
boxscape: "0.1"
title: Shortcut through a box

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 60
    children:
      a:
        type: box
        text: Draft
      b:
        type: box
        text: Review
      c:
        type: box
        text: Publish

connectors:
  c1:
    from: a.right
    to: b.left
    ends:
      to: arrow
  c2:
    from: b.right
    to: c.left
    ends:
      to: arrow
  skip:
    from: a.right
    to: c.left
    ends:
      to: arrow
```

The corrected version is [skip-a-step](examples/skip-a-step.boxscape.yaml), which joins `a.top` to `c.top`.

### Two exits pinned to the same point

**Cite:** `route.overlap`. **Avoid:** write `triage.right`, not `triage.right@0.5`, for every exit on one side; boxscape spaces the ends evenly. Pin a fraction only when the connectors should truly merge. **Fix:** drop the `@fraction`.

```yaml expect=route.overlap
boxscape: "0.1"
title: Exits pinned to one point

elements:
  flow:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 64
      align: center
    children:
      triage:
        type: box
        shape: diamond
        text: Urgent?
        size: [200, fit]
      outcomes:
        type: container
        layout:
          mode: stack
          direction: column
          gap: 32
        children:
          now:
            type: box
            text: Page on-call
          later:
            type: box
            text: Add to backlog

connectors:
  "no":
    from: triage.right@0.5
    to: later.left
    ends:
      to: arrow
    labels:
      - text: "no"
  "yes":
    from: triage.right@0.5
    to: now.left
    ends:
      to: arrow
    labels:
      - text: "yes"
```

The corrected version is [two-exits-one-side](examples/two-exits-one-side.boxscape.yaml).

### A one-word label in a narrow diamond

**Cite:** `layout.text_overflow`. **Avoid:** a diamond's text must fit the middle half of its width, so a single word needs a diamond about three times as wide as the word (200 for `Success?`). Short multi-word phrases wrap and fit at the default 160. **Fix:** widen the diamond or shorten the text.

```yaml expect=layout.text_overflow
boxscape: "0.1"
title: Diamond too narrow

elements:
  ok:
    type: box
    shape: diamond
    text: Success?
    size: [120, fit]
```

```yaml
boxscape: "0.1"
title: Diamond wide enough

elements:
  ok:
    type: box
    shape: diamond
    text: Success?
    size: [200, fit]
```

### A side branch that overlaps its decision

**Cite:** No diagnostic. **Avoid:** `at` names the element's center unless you set `anchor`, so `at: ["valid.right + 80", valid.center]` puts the box's center 80 units from the diamond and the two overlap with no warning. Add `anchor: [start, center]` so the left edge is 80 units away, and always look at the render.

```yaml
boxscape: "0.1"
title: Side branch with room

elements:
  valid:
    type: box
    shape: diamond
    text: Valid?
  retry:
    type: box
    text: Show error
    at: [valid.right + 80, valid.center]
    anchor: [start, center]

connectors:
  "no":
    from: valid.right
    to: retry.left
    ends:
      to: arrow
    labels:
      - text: "no"
```
