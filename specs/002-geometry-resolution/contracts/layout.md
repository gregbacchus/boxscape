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
- **stack** (`direction: row|column`): children placed in order along the main axis with `gap` between; cross-axis placement by `align`.
- **flow**: like stack on the main axis, but start a new line when `main position + child main size + margins > content main size` (strictly greater). Lines stack on the cross axis with `gap`; each line is as thick as its thickest child; `align` positions children within a line.
- **grid** (`columns` N, default 1): children fill cells row-major in flow order; column width = widest cell in the column; row height = tallest cell in the row; `gap` between columns and rows; `align` within the cell.
- **justify** (main axis; stack and flow lines): `start`, `centre`, `end`, `space-between`. Free space is `content main size − children − gaps`; `centre` offset = `round(free / 2)` (P-div); `space-between` shares `free` over `k − 1` gaps with the first gaps receiving the leftover thousandths one each; one child behaves as `start`. Negative free space behaves as `start`.
- **align** (cross axis): `start`, `centre`, `end`, `stretch`; `stretch` resizes only children whose cross size is `fill` or unset.

## L6. Explicit children

Positioned at `at` in the parent's content box using the value forms of 001 (fixed, percent of the content size, relative to a reference plus an offset). They do not take part in flow. A `fit` container includes them in its size. A fixed-size container keeps its size and reports `layout.overflow` for each child outside its bounds unless `clip` is set.

## L7. Slots

Each container type's slots (001 `theme-rules.md`) reserve space on their placement edge (`top` for title, header, subtitle; `bottom` for footer; body fills the rest) before L5 runs, unless placement is `border`. A slot holds the content assigned to it; an empty slot reserves nothing unless the theme says so. Slot boxes are published in `slots`.

## L8. Guarantees

Auto-laid-out siblings never overlap (INV-M5); no coordinate overflows (N1). Explicitly positioned overlap is permitted.
