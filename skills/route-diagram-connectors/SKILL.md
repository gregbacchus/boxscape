---
name: route-diagram-connectors
description: Route and label diagram connectors with boxscape - choose sides and anchors, space several ends, steer around boxes with waypoints, place labels, pick markers, handle crossings and rounded bends. Use when connectors cross boxes, overlap, bend badly, or their labels and arrowheads do not fit.
---

# Route diagram connectors

Read `draw-diagram` first. Most connectors need nothing more than `from`, `to` and `ends`; this skill is for when they do not look right. Fix the layout before fixing the route: a diagram where boxes are arranged so connectors are short and straight needs few tricks.

## Choose sides first

A connector's shape follows from the two sides it joins (see [route-shapes](examples/route-shapes.boxscape.yaml)):

| Sides | Route |
|---|---|
| facing, aligned (`a.right` to `b.left`) | straight line |
| facing, offset | Z (three segments) |
| perpendicular (`d.bottom` to `e.right`) | L (two segments) |
| same side (`a.top` to `b.top`) | U |
| end behind the start | five segments around the boxes |

Prefer facing sides along the reading direction. Use a same-side U for loops and returns that should travel outside the diagram's main flow. A connector may also leave one side and arrive at another with `route: {exit: side, enter: side}` ([exit-enter-sides](examples/exit-enter-sides.boxscape.yaml)); write the map as a block.

A wrapped caption can make one card taller than its neighbor. In a top-aligned row the two side midpoints sit at different heights, so the connector bends. Use `align: center` for a row that may contain different heights. For level top and bottom edges as well, keep the captions to the same line count or give the cards a common height that fits the longest text. See [aligned-card-centers](examples/aligned-card-centers.boxscape.yaml).

## Several connectors on one side

Ends on the same side of an element are spaced evenly automatically, in declaration-independent order ([fan-out-spacing](examples/fan-out-spacing.boxscape.yaml)). Write the bare side (`hub.right`). Add `@fraction` (0 to 1, at most three decimal places, only on top, right, bottom, left) only to put an end at an exact point, and give two ends the same fraction only when they should merge into one line.

## Steering and crossings

- A connector that would run through a box (`route.crosses_element`) is steered with `route: {via: ...}`, a list of `[x, y]` waypoints written as block items; each can use relative values such as `blocker.bottom + 48`. One waypoint per bend ([waypoint-detour](examples/waypoint-detour.boxscape.yaml)).
- Before reaching for waypoints, try moving the boxes or choosing different sides.
- `route: {segments: {"1": 260}}` pins an interior segment of an elbow route (segment 0 leaves the start, the last reaches the end, so those cannot be pinned). Use a number or `start + n` / `end - n`; a percentage needs an owner whose size is fixed.
- Where connectors must cross, one hops over the other ([crossing-jumps](examples/crossing-jumps.boxscape.yaml)); `jumps: over` or `under` chooses, `none` disables. Rearranging to avoid the crossing is better.
- `route: {style: straight}` draws one (possibly diagonal) segment; `curve` a smooth curve.

## Labels and markers

- Labels: `labels:` is a list of `text` with optional `at` (`start`, `mid`, `end`, or a fraction), `offset` and `align` ([label-positions](examples/label-positions.boxscape.yaml)). A label cuts a gap in its line; `style: {label.padding: n}` sets the clearance.
- Leave room: in a stack or flow the gap grows to fit the label; with hand-placed boxes leave the label width plus 40 on the path.
- Markers: `ends: {to: arrow}` and `ends: {from: ..., to: ...}` take one of fourteen markers (`arrow`, `arrow-open`, `vee`, `stealth`, `soft`, `chevron`, `double-chevron`, `dot`, `circle` and others in the format reference); the default marker size is 8 and `style: {marker.size: n}` changes it. Markers follow the first or last segment, including diagonal straight segments ([end-markers](examples/end-markers.boxscape.yaml)).
- Bends: `style: {route.radius: n}` rounds bends; the default theme uses 10 ([rounded-bends](examples/rounded-bends.boxscape.yaml)).

## Examples

| Need | Example |
|---|---|
| Which route shape do I get? | [route-shapes](examples/route-shapes.boxscape.yaml) |
| Straight arrows between cards of different heights | [aligned-card-centers](examples/aligned-card-centers.boxscape.yaml) |
| Fan out from one side | [fan-out-spacing](examples/fan-out-spacing.boxscape.yaml) |
| Go around a box | [waypoint-detour](examples/waypoint-detour.boxscape.yaml) |
| Force the exit and entry sides | [exit-enter-sides](examples/exit-enter-sides.boxscape.yaml) |
| Label positions | [label-positions](examples/label-positions.boxscape.yaml) |
| End markers | [end-markers](examples/end-markers.boxscape.yaml) |
| Crossings | [crossing-jumps](examples/crossing-jumps.boxscape.yaml) |
| Rounded bends | [rounded-bends](examples/rounded-bends.boxscape.yaml) |
| Pin a segment | [pin-segment](examples/pin-segment.boxscape.yaml) |

Search more with `boxscape skills examples "connector labels"`.

## Gotchas

### A marker longer than the last stretch of line

**Cite:** `route.marker_clearance`. **Avoid:** keep the gap between joined boxes at least twice the marker size (`marker.size`, default 8) plus the label width; do not enlarge markers without enlarging the gaps. **Fix:** widen the gap or shrink the marker.

```yaml expect=route.marker_clearance
boxscape: "0.1"
title: Marker bigger than the gap

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 30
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
    style:
      marker.size: 40
```

The same connector with a marker that fits is in [end-markers](examples/end-markers.boxscape.yaml).

### Connectors pinned to the same point

**Cite:** `route.overlap`. **Avoid:** write the bare side for several connectors on one side so they spread evenly; pin the same `@fraction` only to merge them on purpose. **Fix:** drop the fractions.

```yaml expect=route.overlap
boxscape: "0.1"
title: Pinned to one point

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 96
      align: center
    children:
      hub:
        type: box
        text: Hub
        size: [120, 120]
      targets:
        type: container
        layout:
          mode: stack
          direction: column
          gap: 24
        children:
          one:
            type: box
            text: First
          two:
            type: box
            text: Second

connectors:
  c1:
    from: hub.right@0.5
    to: one.left
    ends:
      to: arrow
  c2:
    from: hub.right@0.5
    to: two.left
    ends:
      to: arrow
```

The corrected version is [fan-out-spacing](examples/fan-out-spacing.boxscape.yaml).

### A connector through a box

**Cite:** `route.crosses_element`. **Avoid:** a connector joining boxes with another box between them cuts straight through it; choose sides that route around (top to top, bottom to bottom) and add waypoints in the free space. **Fix:** add `route.via` waypoints below or above the obstacle.

```yaml expect=route.crosses_element
boxscape: "0.1"
title: Straight through a box

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 80
    children:
      a:
        type: box
        text: A
      b:
        type: box
        text: B
      c:
        type: box
        text: C

connectors:
  c1:
    from: a.right
    to: c.left
    ends:
      to: arrow
```

The corrected version, with waypoints, is [waypoint-detour](examples/waypoint-detour.boxscape.yaml).

### Two spellings of the same point

**Cite:** `anchor.coincident`. **Avoid:** `hub.right@0.5` and a bare `hub.right` both mean the middle of the right side when only one connector is there, so mixing them places two ends on one point. Use bare sides for all, or fractions for all. **Fix:** make the spellings consistent.

```yaml expect=anchor.coincident,route.overlap
boxscape: "0.1"
title: Two spellings of one point

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 96
      align: center
    children:
      hub:
        type: box
        text: Hub
        size: [120, 120]
      targets:
        type: container
        layout:
          mode: stack
          direction: column
          gap: 24
        children:
          one:
            type: box
            text: First
          two:
            type: box
            text: Second

connectors:
  c1:
    from: hub.right@0.5
    to: one.left
    ends:
      to: arrow
  c2:
    from: hub.right
    to: two.left
    ends:
      to: arrow
```

Use bare sides for both, as in [fan-out-spacing](examples/fan-out-spacing.boxscape.yaml).

### A fraction outside 0 to 1

**Cite:** `anchor.fraction_range`. **Avoid:** a fraction is the share of the way along a side, so it must lie between 0 (the start of the side) and 1 (its end). **Fix:** pick a value in range.

```yaml expect=anchor.fraction_range
boxscape: "0.1"
title: Fraction out of range

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 80
    children:
      a:
        type: box
        text: A
      b:
        type: box
        text: B

connectors:
  c1:
    from: a.right@1.5
    to: b.left
    ends:
      to: arrow
```

```yaml
boxscape: "0.1"
title: Fraction in range

elements:
  row:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 80
    children:
      a:
        type: box
        text: A
      b:
        type: box
        text: B

connectors:
  c1:
    from: a.right@0.5
    to: b.left
    ends:
      to: arrow
```

### Pinning a segment that does not exist

**Cite:** `route.bad_segment`. **Avoid:** an elbow route has as many segments as its sides need (the warning tells you how many); index 0 and the last cannot be pinned, and straight and curve routes have no segments to pin. Count from the start after merging collinear pieces. **Fix:** use an interior index that exists.

```yaml expect=route.bad_segment
boxscape: "0.1"
title: Segment that does not exist

elements:
  a:
    type: box
    text: A
    at: [100, 100]
  b:
    type: box
    text: B
    at: [400, 260]

connectors:
  c1:
    from: a.right
    to: b.left
    route:
      segments:
        "7": 260
```

A pinned interior segment is in [pin-segment](examples/pin-segment.boxscape.yaml).

### A percentage pin inside a container that fits its content

**Cite:** `layout.cycle`. **Avoid:** a percentage is a share of the owner's size, which cannot depend on its own content; pin segments with numbers unless the owner has a fixed size. **Fix:** use a number.

```yaml expect=layout.cycle
boxscape: "0.1"
title: Percent pin in a fit container

elements:
  a:
    type: box
    text: A
    at: [100, 100]
  b:
    type: box
    text: B
    at: [400, 260]

connectors:
  c1:
    from: a.right
    to: b.left
    route:
      segments:
        "1": 50%
```

The fixed-number version is [pin-segment](examples/pin-segment.boxscape.yaml).
