# Contract: Container Layout

Implements G-020 to G-026 (FR-011 to FR-014a, FR-016).

## L1. Order

1. Cascade and token resolution (001).
2. Text boxes (T1 to T4).
3. **Bottom-up** pass: every element's size from its rules and children.
4. **Top-down** pass: every element's position, from the root.
5. Slots and content boxes are fixed during the top-down pass.

A size or position that depends (directly or through children, parents, percent or relative references) on itself is `layout.cycle`; every element in the cycle is listed and resolution fails (all or nothing).

## L2. Sizes

For each axis, each element has one of: `fixed v`, `fit`, `fill`, or `percent p` of the parent's content box, with optional `min` and `max`.

- `auto` (on a size) behaves as `fit`. Sizes are written `size: [width, height]`, with `min-size` and `max-size` giving the per-axis min and max.
- `fit`: children extent plus padding plus reserved slot space plus explicit children's extents (FR-014a); text boxes use their measured size.
- `percent p`: `round(parent content size × p / 100)` (P-pct); a percent of a `fit` parent is `layout.cycle`.
- `fill`: shares the parent's remaining main-axis space (L3).
- `min`/`max` clamp last; if `min > max` validation already rejected it.

## L3. Fill distribution

Available = parent content main size − fixed and fit children − gaps. If Available ≤ 0 each `fill` child takes its `min` (or 0).
Share = `floor(Available / k)` for `k` fill children; the `Available − k × share` leftover thousandths go **one each** to the first fill children in flow order. A child whose share violates min or max is frozen at the limit, removed, and the remainder re-shared among the rest; repeat while any child violates, at most `k` rounds. The remainder rule applies in every round.

## L4. Flow children and order

Children are ordered by (`order`, id). Excluded from flow: children with `at`, and callouts. Margins add around each child.

## L5. Modes

- **none**: no automatic placement.
- **stack** (`direction: row|column`, default `row`): children placed in order along the main axis with `gap` between; cross-axis placement by `align`. With `wrap: true` a stack behaves exactly as `flow` with the same `direction`; `wrap` has no effect in other modes.
- **flow**: like stack on the main axis, but start a new line when `main position + child main size + margins > content main size` (strictly greater). Lines stack on the cross axis with `gap`; each line is as thick as its thickest child; `align` positions children within a line.
- **grid** (`columns` N, default 1): children fill cells row-major in flow order; column width = widest cell in the column; row height = tallest cell in the row; `gap` between columns and rows; `align` within the cell.
- **justify** (main axis; stack and flow lines): `start`, `centre`, `end`, `space-between`. Free space is `content main size − children − gaps`; `centre` offset = `round(free / 2)` (P-div); `space-between` shares `free` over `k − 1` gaps with the first gaps receiving the leftover thousandths one each; one child behaves as `start`. Negative free space behaves as `start`.
- **align** (cross axis): `start`, `centre`, `end`, `stretch`; `stretch` resizes only children whose cross size is `fill` or unset.

## L6. Explicit children

Positioned at `at` in the parent's content box using the value forms of 001 (fixed, percent of the content size, relative to a reference plus an offset). They do not take part in flow. A `fit` container includes them in its size. A fixed-size container keeps its size and reports `layout.overflow` for each child outside its bounds unless `clip` is set.

## L7. Slots

Each container kind's slots are those fixed by 001 (`group`: title, body; `card`: header, body, footer; `panel`: title, subtitle, body; `lane`: header, body). The **theme** (001 `theme-rules.md`, `containers:` section) sets per slot `placement`, `size`, `align`, `padding`, `gap`, `direction`. Reservation happens before L5 runs, in the kind's slot order, shrinking the content box:

- `placement: top` or `bottom` (and `top-left`, `top-right`, `bottom-left`, `bottom-right`): a band across the full content width on that edge; thickness = `size` if set, else the slot content's height plus `padding` on both sides (so the band is `fit`). The corner forms align the slot content to that corner horizontally; plain `top` and `bottom` centre it unless `align` says otherwise.
- `placement: left` or `right`: a band along the full content height on that edge; thickness = `size` if set, else the slot content's width plus `padding`.
- `placement: border`: the slot overlaps the container's border and reserves nothing.
- Several slots on the same edge stack outward-to-inward in slot order (for example `panel` title above subtitle).
- An empty slot reserves nothing unless the theme sets `size`.
- The body is the remaining content box. Slot boxes are published in `slots`.

## L8. Guarantees

Auto-laid-out siblings never overlap (INV-M5); no coordinate overflows (N1). Explicitly positioned overlap is permitted.

## L9. Canvas (`ResolvedGeometry.canvas`)

- `canvas.size: [w, h]` (fixed): the canvas rectangle is `(0, 0, w, h)` in diagram space; content is not moved.
- `canvas.size: auto` (default): the smallest rectangle containing every element's absolute box, every connector path point (for a curve, its four control points), every label box, and every marker outline point (a circle contributes its bounding square), grown on all four sides by the token `space.canvas`. If the token is absent the margin is `16000` (constant `CANVAS_MARGIN_DEFAULT`). The rectangle's origin is its minimum corner, so coordinates can be negative.
- An empty diagram has the canvas `(0, 0, 2 × margin, 2 × margin)` under `auto`.
