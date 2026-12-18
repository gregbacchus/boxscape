# Layout, alignment and sizing

## Containers lay out their children

| Property | Values | Meaning |
|---|---|---|
| `layout.mode` | `stack`, `flow`, `grid`, `none` | one row or column; wrapping rows; a grid with `columns`; no layout (use `at`) |
| `layout.direction` | `row`, `column` | stack direction |
| `layout.gap` | number | space between children |
| `layout.columns` | number | grid columns |
| `layout.wrap` | boolean | whether a stack wraps on overflow |
| `layout.align` | `start`, `center`, `end`, `stretch` | across the stack direction (`stretch` makes children the same width or height) |
| `layout.justify` | `start`, `center`, `end`, `space-between`, `space-around` | along the stack direction |

A container without `layout`, and the root, lays children out as a row. `order: n` on a child sets its sequence. A child with `at` leaves the flow.

## Sizes

- `size: [w, h]`: each is a number, a percentage of the parent content box (`"50%"`), `fit` (to the content), `fill` (share the leftover space) or `auto`.
- A box defaults to 160 wide and a height that fits its text. Containers default to fit.
- `fill` and percentages need a parent whose size does not depend on its content; otherwise `layout.cycle`.

## Positions

- `at: [x, y]` places the element's anchor point; the default anchor is the center, so `at` is the center. an `anchor` of `start` on both axes makes `at` the top-left corner. Children of a stack, flow or grid ignore `anchor`.
- `at` is measured in the parent's content box: the container size minus padding and slot bands (titles, headers, footers). A child outside it gives `layout.overflow` unless the container clips.
- A relative position follows another element: `at: ["valid.right + 80", valid.center]` with `anchor: [start, center]` puts a box's left edge 80 units right of `valid` and centers it vertically on it.

## Alignment recipes

- Center in the parent: `at: ["50%", "50%"]`.
- Same width tiers: a column stack with `align: stretch`.
- Equal boxes: one shared `size`, or a `grid`.
- A column of steps with a side branch: stack the main path, place the branch with a relative `at` and a start anchor (see `draw-flowchart`).

## Spacing

Use a small set of gaps: 16 inside tight groups, 24 to 32 between siblings, 48 to 64 between boxes joined by a connector, 80 or more with a label on a hand-placed connector. In a stack or flow the gap grows by itself to fit a connector label between facing sides.

## Hand placement checklist

Use it only when you must: one x per column, one y per row, sizes shared by kind, all values multiples of 10, children inside the content box, and render to check.
