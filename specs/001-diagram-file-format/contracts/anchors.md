# Contract: Anchors and Attachment Grammar

Implements FR-022 to FR-025b, FR-030b, FR-030j, FR-031a.

## Attachment string

```
attachment = id ["." target-path] ["." anchor] ["@" fraction]
target-path = slot / "rows." row-id / "cells." row-id "." col-id
anchor      = side / corner / "center" / compass / "ellipse"
side        = "top" / "right" / "bottom" / "left"
corner      = "top-left" / "top-right" / "bottom-left" / "bottom-right"
compass     = "n" / "ne" / "e" / "se" / "s" / "sw" / "w" / "nw"
fraction    = 0 .. 1  (inclusive)
```

Examples: `web` (default anchor), `web.right`, `web.top@0.3`, `db.title.bottom`, `users.rows.email.right`, `blob.ellipse@45` (angle in degrees), `conn1@0.5` (a point on a connector's path, only valid for lead-lines and markers).

If `anchor` is omitted the **default anchor** is chosen deterministically from the geometry: the **side** facing the other end (largest dominant axis; ties resolve in the order right, bottom, left, top). Ends that share a side are spaced evenly along it rather than all at the midpoint (below).

## Fraction on a side (FR-024, FR-024a)

A bare side name (`web.right`) means "this side, auto-spaced among the other ends on it"; only `side@f` is an explicit position, and equal explicit fractions share a point (feature 002, `contracts/anchors-and-spacing.md`).

`side@f`: move along the bounding-box side by fraction `f` from the **start** of the side, then project perpendicular to that side onto the outline, taking the outline point nearest the side. Side start points: `top` from left to right, `right` from top to bottom, `bottom` from left to right, `left` from top to bottom. `f=0` or `1` give the corner-side points. Values outside 0..1 → `anchor.fraction_range`. For `rectangle` and `rounded`, the projection lands on the straight part of the side; if the straight part is shorter than the fractional position (rounded corners), the point is clamped to the nearest end of the straight part. Rounded-corner radius is taken from the effective style (`radius.*`).

## Built-in shape catalog

| Shape | Named anchors | Side fractions land on |
|---|---|---|
| rectangle | 4 side midpoints, 4 corners, center | The side itself |
| rounded | Same as rectangle; corners are the arc midpoints | Straight portion of the side (clamped) |
| ellipse | `n ne e se s sw w nw` (inscribed ellipse points at 0°, 45°, …), center; `ellipse@deg` any angle | Outline point reached by perpendicular projection from the box side; `top@0.5` = `n` |
| diamond | 4 vertices (`top right bottom left` = side midpoints of the box), 4 edge midpoints (`ne se sw nw`), center | The diamond edge nearest the box side |
| cylinder | Rectangle's 4 sides, 4 corners, center, plus `top-ellipse` and `bottom-ellipse` centers (`top-center`, `bottom-center`) | The silhouette outline (straight vertical sides; ellipse arcs at top and bottom) |
| text / icon / svg / table / container / entity / callout | Rectangle family on the element's box (svg: plus the ellipse family, FR-025a, plus declared anchors) | The side itself |

`ellipse@deg`: angle in degrees, 0 at east, increasing clockwise in the Y-down space (so 90 is south). Coordinates are computed in exact integer arithmetic and rounded to thousandths (feature 002, `contracts/anchors-and-spacing.md`; this replaces research R3's `libm`). Ellipse-family anchors on an SVG object use the ellipse inscribed in its bounding box.

> **Status (feature 002):** geometry resolution publishes the ellipse anchors `top right bottom left` (aliases `n e s w`), `ne se sw nw` and `center` (`contracts/anchors-and-spacing.md` A1). An arbitrary `ellipse@degrees` is accepted by the format but **planned** (feature 005 may add an integer method): geometry resolution currently treats it as the `right` anchor.

## Containers and slots (FR-030j)

A container exposes the rectangle family on its box. Each **non-empty** slot (or empty slot whose theme reserves space) is a named sub-target with the rectangle family on the slot's resolved box: `card.header.bottom`. Targeting an empty unreserved slot → `anchor.empty_slot`.

## Tables and entities (FR-031a)

`table.rows.<id>` addresses the row's box; default anchor is the row's `left` or `right` side midpoint (whichever faces the other end). `@f` along the side moves vertically within the row. `table.cells.<row>.<col>` addresses a cell box. Entities address rows by column id; their cells are `key`, `name` and `type`. A row takes the anchors `left`, `right` and `center`.

## Custom anchors (FR-025)

`svg` elements declare `anchors` in `viewBox` space: a point `[x, y]` or an edge range `{ edge: top|right|bottom|left, from: f, to: f }` (then `name@f` interpolates within the range). Scaling follows `fit` (contain: uniform scale, centered; stretch: non-uniform). Custom names must be unique and not collide with the default families (`anchor.name_collision`).

## Connector path points (lead-lines and markers)

`connId@f`: the point at fraction `f` of the connector's resolved path **length** (sum of segment lengths, jumps ignored). Defined only after the connector's route is resolved; a lead-line to a connector point that depends on that callout's own geometry is `layout.cycle`.

## Distinct points requirement (SC-007)

Fractions let up to eight connectors attach to one side at distinct points; two attachments that resolve to the same point are permitted only when authored identically; otherwise a warning `anchor.coincident` is raised for different connectors resolving within 0.5 du on the same side.

> **Amended by [005-element-anchors](../../005-element-anchors/spec.md).** These are *connector anchors* (attachment points). The new `anchor` property of an element is the *element anchor*, a separate idea.
