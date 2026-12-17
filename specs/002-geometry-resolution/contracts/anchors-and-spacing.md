# Contract: Anchors and Connector End Spacing

Implements G-030 to G-033b (FR-023, FR-024, FR-024a, SC-007). Amends 001 `contracts/anchors.md`.

Notation: a box has left `x0`, top `y0`, width `w`, height `h`, right `x1 = x0 + w`, bottom `y1 = y0 + h`, centre `(cx, cy)` with `cx = x0 + round(w / 2)` and `cy = y0 + round(h / 2)` (P-mid). Half-axes `a = round(w / 2)`, `b = round(h / 2)`.

## A1. Published anchors per shape

| Shape | Anchors |
|---|---|
| rectangle | `top right bottom left` (side midpoints), `top-left top-right bottom-left bottom-right` (corners), `centre` |
| rounded (radius `r`, clamped to `min(w, h) / 2`) | as rectangle, except each corner anchor is the **arc midpoint**: for the top-left corner `(x0 + r − round(r × 707107 / 10⁶), y0 + r − round(r × 707107 / 10⁶))` (P-frac), mirrored for the other corners |
| ellipse | `top right bottom left` (extremes), `ne se sw nw` at `dx = round(a × 707107 / 10⁶)`, `dy = round(b × 707107 / 10⁶)` from the centre, `centre`; corner names `top-left` etc. are not published |
| diamond | `top right bottom left` (the four vertices), `ne se sw nw` (midpoints of the edges, P-mid), `centre` |
| cylinder | rectangle family on the bounding box, plus `top-centre` and `bottom-centre` (centres of the cap ellipses: `(cx, y0 + ry)` and `(cx, y1 − ry)`) |
| text, icon, container, other box-like | rectangle family on the element's box |

Cylinder cap half-height: `ry = round(min(w, h) / 6)` (P-div), at most `h / 2`.

The compass names `n e s w` are aliases of `top right bottom left` on an ellipse.

## A2. Side fractions `side@f` (FR-024a)

Define the start of each side as in 001 (`top` and `bottom` from left to right, `left` and `right` from top to bottom). Let `t = round(side length × f / 1000)` (P-frac). The position along the box side is `t`; the outline point is the point reached by moving perpendicular from there, taking the outline point nearest the side:

| Shape | Point for `top@f` (other sides by symmetry) |
|---|---|
| rectangle | `(x0 + t, y0)` |
| rounded | `(x0 + clamp(t, r, w − r), y0)` (straight portion only) |
| ellipse | `dx = x0 + t − cx`; `(x0 + t, cy − round_sqrt(b² × (a² − dx²), a²))` |
| diamond | `x = x0 + t`; if `x ≤ cx`: `y = cy − round((x − x0) × h / w)` else `y = cy − round((x1 − x) × h / w)` |
| cylinder | `dx = x0 + t − cx`; top: `y = y0 + ry − round_sqrt(ry² × (a² − dx²), a²)`; bottom: `y = y1 − ry + round_sqrt(ry² × (a² − dx²), a²)`; left and right: `(x, y0 + clamp(t, ry, h − ry))` |

`f = 0` and `f = 1` are the side's start and end under these formulas (for an ellipse these are the extreme points on the other axis).

## A3. Default anchor and bare side names (amends 001)

An attachment without `@f` is **spaced** (A4), whether it names a side (`web.right`), no anchor (`web`), or a corner/centre/compass anchor (those keep their fixed points and are not spaced).

- With no anchor named, the side is chosen by the dominant axis from this element's box centre toward the other end's element box centre; ties resolve right, bottom, left, top.
- A spaced attachment's point is the result of A4 and then A2 at that fraction.
- Named corner, centre, compass and shape-specific anchors are fixed points and never move.

## A4. Even spacing along a side (G-033, G-033a, G-033b)

For each **attachment target box and side** (an element's box, or a slot's box such as `card.header`, and one of its four sides) with attached ends:

1. **Fixed ends**: ends with explicit `@f`. Ends with equal `f` share the point (the only way to share).
2. **Unpositioned ends**: the `n` spaced ends. If `n = 0`, stop.
3. Cut `[0, 1000]` (thousandths of the side length) at the distinct explicit fractions into `e + 1` intervals (empty intervals allowed).
4. Apportion the `n` ends to intervals by largest remainder on the interval lengths: quota `n × length_i / 1000`; floors first, then one more each to the largest fractional remainders, ties to the lower interval. Zero-length intervals receive none.
5. In an interval of length `L` (start `s`) holding `m` ends, end `i` (1 to `m`) sits at `s + round(L × i / (m + 1))` (P-spacing), in fractions of the side.
6. **Order**: unpositioned ends take positions in ascending order of the other end's element box centre projected on the side axis (left to right for top and bottom; top to bottom for left and right); ties by connector id, then start before end. For a self-loop the "other end" is the same element, so ties fall to start before end.
7. The resolved fraction is stored in `ConnectorGeometry.start/end.fraction` with `spaced: true`.

A single unpositioned end on a side with no explicit ends lands at fraction 500 (the midpoint).

## A5. Distinctness (SC-007)

Up to 8 (and in general any number of) connector ends on a side occupy distinct points unless authored with equal explicit `@f`. Two ends that resolve to points within 500 thousandths of each other without equal authored fractions raise `anchor.coincident` (warning).

## A6. Slots and rows

Anchors on a container slot use the rectangle family on the slot box (001). Row and cell anchors arrive with feature 003 and use A2 unchanged.
