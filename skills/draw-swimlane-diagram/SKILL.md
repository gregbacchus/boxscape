---
name: draw-swimlane-diagram
description: Draw swim lane (swimlane, cross-functional) diagrams with boxscape - lanes per team or system, steps in aligned columns, handoffs between lanes. Use when asked for a swim lane diagram, a cross-team process, a handoff diagram or "who does what when".
---

# Draw a swim lane diagram

Read `draw-diagram` first for the workflow and format basics; read `draw-flowchart` for decisions and branches, which work the same inside a lane. This skill covers lanes, columns and handoffs.

## The recipe

1. **One column container holds the lanes**: `layout: {mode: stack, direction: column, gap: 0}` (written as a block in the file). Its children are `type: container` with `kind: lane`. You never position the lanes; the stack does.
2. **Every lane gets the same width** in `size: [width, height]`, so the lanes line up. A lane's `slots: {header: Name}` is its title, a 40-wide band down the left edge with vertical text.
3. **Pick the columns first.** Decide an x for each moment in time (for example `80`, `320`, `560`, 240 apart) and use only those x values for steps in every lane. Steps in the same column are vertically aligned across lanes, and a step's column tells the reader when it happens.
4. **Place steps with `at: [x, "50%"]`.** `at` is measured in the lane's content box (right of the header band, inside the padding), x is the step's center, and `"50%"` centers it across the lane whatever the lane height.
5. **Size each lane for its tallest step**: content box height is the lane height minus about 56 of padding, so a 50-tall step needs a lane of about 110 or more and 140 reads comfortably. If a step does not fit, `layout.overflow` states the content box size and how far the step spans.
6. **Connect steps**: down or up between lanes use `bottom` to `top` (or `top` to `bottom`); along a lane use `right` to `left`. Connectors may cross lanes freely. Color lanes with hue classes (`class:` list with one hue).

Gap between columns: at least step width + 80 where a connector with a label must fit. With 140-wide steps, columns 240 apart leave 100.

## Examples

| Need | Example |
|---|---|
| Two lanes, a handoff each way | [two-lane-handoff](examples/two-lane-handoff.boxscape.yaml) |
| Three lanes with a decision and a side exit | [three-lanes-decision](examples/three-lanes-decision.boxscape.yaml) |
| Sizing a lane for a tall step | [lane-height](examples/lane-height.boxscape.yaml) |
| Labeled handoffs | [labeled-handoffs](examples/labeled-handoffs.boxscape.yaml) |
| Shared columns across three lanes | [aligned-columns](examples/aligned-columns.boxscape.yaml) |

Search more with `boxscape skills examples "swim lane"`.

## Check before you finish

Render and look: every step inside its lane, steps in a column aligned, no connector running through a step, labels clear of lines. The gotchas name the warnings.

## Gotchas

### A lane too short for its step

**Cite:** `layout.overflow`. **Avoid:** size every lane for its tallest step plus about 56 of padding; 140 is a safe height for 50-tall steps. A step's x is its center, so keep it at least half its width from the content box's left edge. **Fix:** make the lane taller or the step smaller; the warning prints the content box size.

```yaml expect=layout.overflow
boxscape: "0.1"
title: Lane too short for its step

elements:
  lane:
    type: container
    kind: lane
    size: [500, 100]
    slots:
      header: Review
    children:
      notes:
        type: box
        text: Collect feedback
        at: [120, 50%]
        size: [180, 80]
```

```yaml
boxscape: "0.1"
title: Lane sized for its step

elements:
  lane:
    type: container
    kind: lane
    size: [500, 140]
    slots:
      header: Review
    children:
      notes:
        type: box
        text: Collect feedback
        at: [120, 50%]
        size: [180, 80]
```

### A handoff that runs through a step in another lane

**Cite:** `route.crosses_element`. **Avoid:** when a connector spans more than one lane, keep the lanes in between clear of steps in that column, or move the step to another column. **Fix:** change a column or route with `via` (see `route-diagram-connectors`).

```yaml expect=route.crosses_element
boxscape: "0.1"
title: Handoff through a step

elements:
  lanes:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 0
    children:
      a:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Customer
        children:
          start:
            type: box
            text: Start
            at: [100, 50%]
            size: [140, 50]
      b:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Support
        children:
          middle:
            type: box
            text: Middle
            at: [100, 50%]
            size: [140, 50]
      c:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Finance
        children:
          end:
            type: box
            text: End
            at: [100, 50%]
            size: [140, 50]

connectors:
  c1:
    from: start.bottom
    to: end.top
    ends:
      to: arrow
```

```yaml
boxscape: "0.1"
title: Handoff beside a step

elements:
  lanes:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 0
    children:
      a:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Customer
        children:
          start:
            type: box
            text: Start
            at: [100, 50%]
            size: [140, 50]
      b:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Support
        children:
          middle:
            type: box
            text: Middle
            at: [300, 50%]
            size: [140, 50]
      c:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Finance
        children:
          end:
            type: box
            text: End
            at: [100, 50%]
            size: [140, 50]

connectors:
  c1:
    from: start.bottom
    to: end.top
    ends:
      to: arrow
```

### Two handoffs pinned to one point

**Cite:** `route.overlap`. **Avoid:** write `start.bottom`, not `start.bottom@0.5`, for each handoff leaving one side; boxscape spaces the ends evenly. **Fix:** drop the `@fraction`.

```yaml expect=route.overlap
boxscape: "0.1"
title: Handoffs pinned to one point

elements:
  lanes:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 0
    children:
      a:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Customer
        children:
          start:
            type: box
            text: Start
            at: [200, 50%]
            size: [140, 50]
      b:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Support
        children:
          left:
            type: box
            text: Left
            at: [100, 50%]
            size: [140, 50]
          right:
            type: box
            text: Right
            at: [300, 50%]
            size: [140, 50]

connectors:
  c1:
    from: start.bottom@0.5
    to: left.top
    ends:
      to: arrow
  c2:
    from: start.bottom@0.5
    to: right.top
    ends:
      to: arrow
```

```yaml
boxscape: "0.1"
title: Handoffs spaced apart

elements:
  lanes:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 0
    children:
      a:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Customer
        children:
          start:
            type: box
            text: Start
            at: [200, 50%]
            size: [140, 50]
      b:
        type: container
        kind: lane
        size: [500, 140]
        slots:
          header: Support
        children:
          left:
            type: box
            text: Left
            at: [100, 50%]
            size: [140, 50]
          right:
            type: box
            text: Right
            at: [300, 50%]
            size: [140, 50]

connectors:
  c1:
    from: start.bottom
    to: left.top
    ends:
      to: arrow
  c2:
    from: start.bottom
    to: right.top
    ends:
      to: arrow
```

### Ragged columns

**Cite:** No diagnostic. **Avoid:** nothing warns when steps in different lanes sit at slightly different x values, but every connector between them gets a bend and the diagram looks careless. Choose the columns once and reuse them; a step that is not directly below its predecessor should be a whole column away, not a few units. See [aligned-columns](examples/aligned-columns.boxscape.yaml).

```yaml
boxscape: "0.1"
title: Steps on shared columns

elements:
  lanes:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 0
    children:
      dev:
        type: container
        kind: lane
        size: [480, 130]
        slots:
          header: Developer
        children:
          commit:
            type: box
            text: Commit
            at: [100, 50%]
            size: [120, 50]
      ci:
        type: container
        kind: lane
        size: [480, 130]
        slots:
          header: CI
        children:
          build:
            type: box
            text: Build
            at: [100, 50%]
            size: [120, 50]

connectors:
  c1:
    from: commit.bottom
    to: build.top
    ends:
      to: arrow
```
