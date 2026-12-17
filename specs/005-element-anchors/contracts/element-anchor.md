# Contract: Element Anchor

Implements FR-001 to FR-008, FR-019 to FR-021. Amends 001 `value-forms.md` (`at`) and 002 `layout.md` L6, L10.

## A1. Syntax

`anchor: [h, v]`. `h` and `v` are each `start`, `center` or `end`. `start` is left (x) or top (y); `end` is right or bottom. Default `[center, center]`. Valid on `box`, `text`, `container`. Not a style property.

## A2. Meaning

For an element with `at`, the *anchor point* of its resolved box is placed at the resolved `at`. With box size `(w, h)` and `at = (ax, ay)`: `x = ax − dx`, `y = ay − dy` where `d = 0` (start), `rdiv(size, 2)` (center) or `size` (end). `rdiv` is round half away from zero on thousandths (P-div); sizes are exact thousandths, so only a size with an odd thousandth rounds.

Table (box 160 × 40, `at: [100, 100]`):

| `anchor` | box x, y |
|---|---|
| `[start, start]` | 100, 100 |
| `[center, start]` | 20, 100 |
| `[end, start]` | −60, 100 |
| `[start, center]` | 100, 80 |
| `[center, center]` (default) | 20, 80 |
| `[end, center]` | −60, 80 |
| `[start, end]` | 100, 60 |
| `[center, end]` | 20, 60 |
| `[end, end]` | −60, 60 |

Odd example: size `0.001` wide, `at: [10, 10]`, center: `rdiv(1, 2) = 1` thousandth (half away from zero), so `x = 10 − 0.001 = 9.999`.

## A3. `at` value forms

Unchanged: fixed, token, percent (of the parent's content size), relative (`id.part ± offset`). The value is the coordinate of the anchor point. A relative value that names `b.left` places the anchor point on `b`'s left edge.

## A4. No `at`

A container with no `layout` (and the diagram root, which behaves as an unstyled container) uses `flow`, direction `row`, gap from the style (0 by default). Children without `at` take part in that flow; children with `at` are outside it and are placed by `at` and `anchor`. Only in an explicit `layout: {mode: none}` container does an element without `at` have its anchor point at the container's local origin `[0, 0]`. In `stack`, `flow` and `grid` containers `anchor` is accepted and ignored for in-flow children. A fixed-size container whose child ends up outside it reports `layout.overflow` as before.

## A5. Relative size

`size: [ref, …]` where an axis value is a relative reference: size = `max(0, coordinate(ref) − at_coord)` where `at_coord` is the element's `at` coordinate on that axis (the anchor point), or 0 without `at`. This is independent of the anchor, so there is no cycle.

## A6. Errors

| Code | When | Hint |
|---|---|---|
| `schema.wrong_type` | `anchor` is not a two-element array | `anchor: [center, center]` form |
| `schema.bad_enum` | a value is not `start`, `center`, `end` | lists the three; names the en-US spelling when the value is an old spelling or a `left/right/top/bottom` word |
| `schema.unknown_property` | `anchor` on a slot element or connector | explains placement belongs to the owning container |

All problems of a document are reported in one pass (INV-I4).
