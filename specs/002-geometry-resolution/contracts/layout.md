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
- `fit`: the tight bounds of the children (in-flow and explicit; a container pans, so negative coordinates are included, see the panning contract) plus padding plus reserved slot space; text boxes use their measured size.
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
- **justify** (main axis; stack and flow lines): `start`, `center`, `end`, `space-between`. Free space is `content main size − children − gaps`; `center` offset = `round(free / 2)` (P-div); `space-between` shares `free` over `k − 1` gaps with the first gaps receiving the leftover thousandths one each; one child behaves as `start`. Negative free space behaves as `start`.
- **align** (cross axis): `start`, `center`, `end`, `stretch`; `stretch` resizes only children whose cross size is `fill` or unset.

## L6. Explicit children

Positioned by `at` in the parent's local coordinates using the value forms of 001 (fixed, percent of the content size, relative to a reference plus an offset). `at` is where the element's *anchor point* goes (`anchor`, default center; see the element anchor contract), not its top-left corner. They do not take part in flow. A `fit` container wraps them (it pans to include negative coordinates). A fixed-size container keeps its size and reports `layout.overflow` for each child outside its bounds unless `clip` is set.

## L7. Slots

Each container kind's slots are those fixed by 001 (`group`: title, body; `card`: header, body, footer; `panel`: title, subtitle, body; `lane`: header, body). The **theme** (001 `theme-rules.md`, `containers:` section) sets per slot `placement`, `size`, `align`, `padding`, `gap`, `direction`. Reservation happens before L5 runs, in the kind's slot order, shrinking the content box (amended by 005 FR-060: bands start at the container's edge, and on an edge with slots the content box starts at the larger of the padding and the reserved thickness):

- `placement: top` or `bottom` (and `top-left`, `top-right`, `bottom-left`, `bottom-right`): a band across the full content width on that edge; thickness = `size` if set, else the slot content's height plus `padding` on both sides (so the band is `fit`). The corner forms align the slot content to that corner horizontally; plain `top` and `bottom` center it unless `align` says otherwise.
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

## L10. Defaults and details fixed by implementation

These rules close gaps found while building the fixtures (G-083). They apply on top of L1 to L9.

**Evaluation.** Sizes and positions are evaluated on demand with memoization. Asking for a quantity that is already being computed is a cycle (`layout.cycle`, listing every element on the path between the two requests, in dependency order). The quantities are: an element's width and height, its position in the parent content box, and its absolute origin.

**Sources of defaults.**
- `layout` absent on a container, and the diagram root: mode `flow`, direction `row`, gap from the style property (0 by default). Children with `at` are not part of the flow. Under an explicit `none`, an element with no `at` has its anchor point at the local origin `(0, 0)`.
- `stack` and `flow` direction `row`; `align` `start`; `justify` `start`; `columns` 1.
- Container padding: the `padding` property, else the style property `padding`, else 0. Gap: `layout.gap`, else the style property `gap`, else 0. Box and `text` element padding: the style property `padding`, else 0. A `$token` is resolved from the token table; a token that is not a number is treated as 0.
- `size` absent, or a keyword `auto`, per axis: a box takes the theme tokens `size.box.width` and `size.box.height` (a length or `fit`; see the default size contract); every other element is `fit`.
- A `Relative` value used as a size is the distance from the element's own position on that axis to the referenced coordinate, never below 0.
- A relative reference yields the coordinate on the needed axis of the named anchor, in diagram space, converted into the parent's local coordinates by subtracting the parent's local origin (for a target inside the parent, measured in the local space directly). A bare id means the element's `center`. In this version the anchors `top`, `right`, `bottom`, `left`, `top-left`, `top-right`, `bottom-left`, `bottom-right` and `center` of the element's box are available; other anchor names are completed by the anchor tasks.

**Text in boxes.** A `box` or `text` element's label is measured by T1 to T3 with `font.family`, `font.weight` (default 400), `font.size` (default 14000) and `line.height` (default 1250) from the effective style. It wraps at a definite width only: the element's fixed width minus horizontal padding, or `max-width` minus horizontal padding, the smaller of the two when both exist. The natural size is the text size plus padding (a box with no text: padding only). The text block is placed inside the content box (the box less padding): horizontally by `text.align` (default `center` for a box, `start` for a text element), vertically by `text.valign` (default `middle` for a box, `top` for a text element); centering uses P-div. `TextBox.at` publishes the block's top-left corner in diagram space.

**`fill` outside flow.** Under mode `none`, and for an element positioned by `at`, `fill` means the parent's content size on that axis. In a `grid`, `fill` stretches the child to its cell and contributes its minimum (or 0) to the track.

**Root.** The root is a `none` container. Its content box is the fixed canvas rectangle when `canvas.size` is fixed; with `auto` it has no definite size, so a percent or `fill` at the root is `layout.cycle`.

**Warnings.** `layout.overflow` (warning) for each child whose box leaves its parent's content box (negative or beyond), unless the parent has `clip`. `layout.text_overflow` (warning) when a word is wider than the available width, or the text block is taller than the content box of an element whose height is not `fit`.

**Slots.** Slot content is laid out as an anonymous element (a text shorthand is a `text` element with the effective style of the container's slot). Its band is reserved per L7; the content is placed in the band by the slot's `align` (default `start`; plain `top`/`bottom` bands default to `center`) and the band's vertical center for `top`/`bottom` and horizontal center for `left`/`right` bands. `padding` of the slot layout is the band padding on all sides. The published `slots` entry has the band rectangle and the text block.

> **Amended by [005-element-anchors](../../005-element-anchors/spec.md).** L2 (`fit` wraps tight bounds), L6 (`at` positions the anchor point) and L10 (default box size from tokens, no-`at` placement) are amended; see the element anchor, panning and default size contracts.
