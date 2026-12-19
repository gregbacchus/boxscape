---
name: draw-architecture-diagram
description: Draw system and software architecture diagrams with boxscape - layered tiers, nested groups (regions, networks, services), grids of services, color-coded ownership and connectors across boundaries. Use when asked for an architecture, infrastructure, system context, component or deployment diagram.
---

# Draw an architecture diagram

Read `draw-diagram` first for the workflow and format basics. Architecture diagrams are mostly containers: groups of boxes inside groups. Let the containers do the layout.

## The recipe

1. **List the groups and what is in them** before writing: tiers (presentation, services, data), scopes (region, network, subnet), owners (teams). Draw only the boxes that matter at this zoom level.
2. **Choose the container kind**: `panel` for a titled tier or region (put `title` and an optional `subtitle` under `slots`), `group` for a lightly bordered scope, `card` for a header and footer, `lane` for swim lanes (see `draw-swimlane-diagram`).
3. **Give each container a `layout`** (stack row or column, or `grid` with `columns`) and leave its size alone. A container with no `size` fits its children, so the outer containers grow around the inner ones and nothing overflows.
4. **Layers stack in a column** with `align: stretch` so every tier is the same width; set `justify: center` inside a tier to center its boxes.
5. **Color means something.** Tint a container with one hue class (`class:` list, hues gray, blue, indigo, violet, green, amber, rose). Unclassed boxes inside a tinted container render as white cards, which reads well. Use a neutral outer panel and one accent for a nested component you want to emphasize. Check neighboring fills at the intended viewing size: blue and indigo can look similar, depending on the theme. Use titled boundaries to make the hierarchy readable in grayscale. Add a legend when more than two colors carry meaning.
6. **Connect with `from: id.side`.** Connectors may cross container borders freely. Label the protocol or the data on a hop only when it helps; in a stack the gap grows for the label.
7. **Keep connectors few.** Draw the relationships the reader needs; a diagram where every box connects to every other is a table. Group, then connect groups.

## Examples

| Need | Example |
|---|---|
| Two adapters, a nested core and an adjacent tooling panel | [shared-core](examples/shared-core.boxscape.yaml) |
| Layered tiers, equal widths | [three-tiers](examples/three-tiers.boxscape.yaml) |
| Region, network, subnets (nesting) | [nested-groups](examples/nested-groups.boxscape.yaml) |
| Many similar services | [service-grid](examples/service-grid.boxscape.yaml) |
| Color by owner, with a legend | [tinted-ownership](examples/tinted-ownership.boxscape.yaml) |
| Connectors across group borders | [cross-boundary](examples/cross-boundary.boxscape.yaml) |

Start from the shared-core example when adapters call one library. Its transparent row groups the adapter cards for alignment, its arrows meet the library boundary, and its internal processing steps read left to right. The tooling panel uses its own column for build-time steps.

```sh
boxscape skills export ./drawing-skills
boxscape render ./drawing-skills/draw-architecture-diagram/examples/shared-core.boxscape.yaml -o shared-core.png
```

Search more with `boxscape skills examples "tiers"`.

## Sizing rules

- A container sized `fit` (the default) wraps its children; a container with a fixed `size` does not grow, and a child that does not fit gives `layout.overflow`.
- A percentage or `fill` size needs a parent whose size does not depend on its content; against a fit parent it gives `layout.cycle`.
- A box inside a container is placed by the container's layout; give a child `at` only to take it out of the flow.
- Data stores: `shape: cylinder`.

## Check before you finish

Inspect the PNG at the size readers will see it. Check that sibling cards align, captions wrap as intended, arrows follow the reading order without crossing boxes, and nested boundaries remain distinct. The gotchas name the warnings.

## Gotchas

### A percentage inside a container that fits its content

**Cite:** `layout.cycle`. **Avoid:** a container with no `size` takes its size from its children, so a child cannot be a percentage of it. Either give the container a fixed size, or give the child a fixed size. **Fix:** set a number on one side.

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

### A container sized by hand that is too small

**Cite:** `layout.overflow`. **Avoid:** leave containers at their default `fit` size so they grow around their children; set a fixed `size` only for a deliberate frame. **Fix:** remove the `size` or enlarge it (the warning prints the content box size and where the child lies).

```yaml expect=layout.overflow
boxscape: "0.1"
title: Container too small for its children

elements:
  group:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 24
    size: [220, 120]
    children:
      a:
        type: box
        text: Orders
      b:
        type: box
        text: Billing
```

```yaml
boxscape: "0.1"
title: Container that fits its children

elements:
  group:
    type: container
    layout:
      mode: stack
      direction: row
      gap: 24
    children:
      a:
        type: box
        text: Orders
      b:
        type: box
        text: Billing
```

### A connector that passes through a middle tier

**Cite:** `route.crosses_element`. **Avoid:** when a connector skips a layer, leave and enter on a side that is clear of the boxes in between, or route through the gap with `route.via` (see `route-diagram-connectors`); better still, connect each tier only to the next. **Fix:** change the sides.

```yaml expect=route.crosses_element
boxscape: "0.1"
title: Connector through the middle tier

elements:
  tiers:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 56
      align: center
    children:
      top:
        type: box
        text: Web app
      middle:
        type: box
        text: Orders
      bottom:
        type: box
        text: Database

connectors:
  c1:
    from: top.bottom
    to: bottom.top
    ends:
      to: arrow
```

```yaml
boxscape: "0.1"
title: Connector beside the middle tier

elements:
  tiers:
    type: container
    layout:
      mode: stack
      direction: column
      gap: 56
      align: center
    children:
      top:
        type: box
        text: Web app
      middle:
        type: box
        text: Orders
      bottom:
        type: box
        text: Database

connectors:
  c1:
    from: top.right
    to: bottom.right
    ends:
      to: arrow
```

### A misspelled color class

**Cite:** `ref.unknown_class`. **Avoid:** use the hue names exactly: gray, blue, indigo, violet, green, amber, rose (see [format primer](../draw-diagram/references/format-primer.md)). A class nothing selects only warns, and the box silently stays default blue. **Fix:** spell the class as the warning's hint suggests.

```yaml expect=ref.unknown_class
boxscape: "0.1"
title: Misspelled class

elements:
  a:
    type: box
    class:
      - bluee
    text: API
```

```yaml
boxscape: "0.1"
title: Valid class

elements:
  a:
    type: box
    class:
      - blue
    text: API
```
