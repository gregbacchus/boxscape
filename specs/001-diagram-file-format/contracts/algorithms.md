# Contract: Normative Algorithms

Everything here is **fully specified so two implementations produce identical geometry** (FR-016, FR-016a, SC-011). All lengths are `Len` (thousandths of a du); "round" means round half away from zero. Constants marked **[provisional]** are proposed defaults to confirm during contract review; they live in the theme token set or in this contract, never in tool code.

Resolution order for a document: (1) style cascade → (2) text measurement → (3) container layout bottom-up sizes then top-down positions → (4) anchors → (5) connector routes → (6) jumps → (7) mind map layout runs inside step 3 for `mindmap` containers → (8) callout auto-placement → (9) lead-lines → (10) legends. Callouts with `place: auto` are placed after all other geometry is known and never change it.

## A1. Text measurement (FR-016b)

> **Superseded by feature 002** (`specs/002-geometry-resolution/contracts/numerics-and-text.md`): the reference fonts, tables, wrapping rule and line height are specified there; this section is kept for history.

- Font selection: effective `font.family` → reference family (`sans`/`serif`/`mono`) by generic keyword or the built-in alias table; unknown → `sans`. Weight ≥ 600 → bold table, else regular.
- Width of a string = Σ advance(code point) × size / 1000, advances from the reference tables in thousandths of em, no kerning. Fallback advances: CJK/Hangul/full-width/emoji 1000; combining marks 0; others unlisted 600.
- Line breaking: opportunities after a space and after `-`; hard breaks at `\n`. Greedy fill to the available width; spaces at a break are dropped; a word longer than the width occupies its own line and overflows (`layout.text_overflow` warning).
- Line height = `font.size × line.height` (token, default 1.25 **[provisional]**); text box height = lines × line height; width = max line width. Right-to-left text is measured by the same widths (display order is a renderer concern).

## A2. Container layout (FR-012 to FR-014a)

> **Superseded by feature 002** (`specs/002-geometry-resolution/contracts/layout.md`): layout is specified there with exact fill redistribution; this section is kept for history.

Inputs: kind, layout mode, padding, gap, align, justify, children (non-excluded), sizes.

1. **Sizing pass (bottom-up)**: content-fit (`fit`) size = children extent + padding (+ slot sizes); `fill` takes the remaining parent main-axis space shared **equally** among `fill` siblings after fixed/fit sizes and gaps; percent sizes use the parent's content box; min/max clamp last.
2. **Flow children**: ordered by (`order`, id); callouts, explicitly positioned children (`at` present), and `place: auto` callouts are **excluded** from flow.
3. **Modes**: `stack` (main axis from `direction: row|column`), `flow` (wrap on main-axis overflow, rows aligned by `align`), `grid` (`columns` N, row-major in flow order, column width = max cell width in that column, row height = max cell height in that row, `gap` between). `none` places no children automatically.
4. **Align** (cross axis: `start|center|end|stretch`) and **justify** (main axis: `start|center|end|space-between`).
5. **Explicit children** are positioned at `at` relative to the container **content box** (inside padding). A `fit` container includes explicit children's extents (FR-014a); a fixed container keeps its size and emits `layout.overflow` unless `clip: true`.
6. **Slots** are laid out per kind and theme (theme-rules.md): they reserve space on their placement edge, reducing the content box before step 3, unless placement is `border` (overlaps the border, reserves nothing).
7. **Cycles**: a size depending (transitively) on itself → `layout.cycle`; the elements involved are listed.

## A3. Default elbow route (FR-027a to FR-027c)

> **Superseded by feature 002** (`specs/002-geometry-resolution/contracts/routes-and-jumps.md`): the 3-segment limit is removed and the rules below are replaced.

Given resolved start point S with exit direction dS and end point E with entry direction dE (direction = outward normal of the anchor's side; for corners/center/interior anchors, the dominant axis toward the other end; ties right > bottom > left > top):

1. **Facing, aligned** (dS opposite dE and ranges overlap on the perpendicular axis): straight segment if both anchors share the coordinate on that axis (within 0.5 du); otherwise **3 segments**: out from S along dS to `m`, across, then to E, where `m` is the midpoint between S and E along the main axis. `segments` may pin `m` (fixed/percent/relative/end-relative).
2. **Facing, offset** is case 1 (the Z shape).
3. **Perpendicular** (dS ⟂ dE): **2 segments** (L shape) when the corner point `(S.x, E.y)` or `(E.x, S.y)` lies in the forward half-planes of both anchors; otherwise 3 segments with a stub of `route.stub` (**[provisional]** 16 du) outward from the end that cannot reach.
4. **Same direction / U shape** (dS = dE): 3 segments extending `route.stub` (16 du) beyond the further of S and E along the outward direction, then across, then back.
5. **Self-loop** (same element): U shape on the chosen side with `route.stub`.
6. **Waypoints** (`via`): the default route is applied between consecutive points; the direction at each waypoint is the axis of the preceding segment, then the dominant axis toward the next point.
7. The route is **orthogonal**; zero-length segments are removed; consecutive collinear segments merge. No obstacle avoidance (FR-027a). A tool MAY warn `route.crosses_element` (FR-027c) when a resolved segment intersects the interior of a non-endpoint, non-ancestor element.
8. `straight` = one segment S→E. `curve` = cubic Bézier with control points at distance `d = 0.5 × |E − S|` along dS and dE **[provisional]**.

## A4. Line jumps (FR-028a, FR-028b)

> **Superseded by feature 002** (`specs/002-geometry-resolution/contracts/routes-and-jumps.md`): jump rules are specified there; this section is kept for history.

For each pair of connector segments that cross at a point strictly inside both segments:
- horizontal-over-vertical by default: the horizontal segment hops;
- if both connectors set `jumps: over` (or both `under`) at that crossing, or one is `none`: `none` on either side → that connector's segment does not hop and (if the other is `over`) the other hops; conflicting overrides resolved by the lexicographically smaller connector id hopping;
- T-junctions, shared endpoints, and collinear overlap produce no hop (collinear overlap emits `route.overlap` warning).
Hop geometry: arc diameter `jump.size` token (**[provisional]** 8 du) centered on the crossing, shape from `jump.shape` (`arc|gap|square`); hops closer than `jump.size` to a bend or end marker are omitted. Lead-lines default `jumps: none`.

## A5. Mind map layout (FR-034a)

Two-sided tree centered on the root topic:
- Level spacing = `mindmap.level-gap` token **[provisional]** 48 du; sibling spacing = `mindmap.sibling-gap` **[provisional]** 12 du.
- First-level topics go to their `side`; topics without `side` alternate right, left, right… in (`order`, id) order.
- Each topic's subtree height = max(its own height, Σ children subtree heights + gaps). Children are stacked in (`order`, id) order and centered on the parent's center line; the whole side is centered vertically on the root.
- A topic with `at` is positioned there (value forms) and its descendants are laid out relative to it; siblings' layout ignores its subtree.
- Branches are connectors from the parent's facing side midpoint to the child's facing side midpoint using the A3 default elbow route, styled by `branch` selectors with `depth-N` classes.

## A6. Callout auto-placement (FR-030h, FR-030i)

> **Superseded by feature 009** (`specs/009-callouts/contracts/callouts.md`): placement is the default when `at` is absent, and connectors are obstacles; this section is kept for history.

For each callout with `place: auto`, processed in ascending id order:
1. Target point T and preferred directions (author `prefer`, default `[right, bottom, left, top]`).
2. Candidate k for direction d at step n (n = 1, 2, …, N): the callout box with its nearest edge-midpoint at `T + d × (gap + n × step)`; defaults `gap = space.callout-gap` **[provisional]** 12 du, `step` = 16 du, `N` = 40 (**max search distance** = gap + 640 du).
3. Candidate order: for n ascending, directions in preference order.
4. Obstacles: element boxes (excluding the callout's target element and ancestors), text boxes, all previously placed callouts (explicit and auto, boxes inflated by `gap`), legend boxes. Connectors are not obstacles.
5. First candidate with no overlap wins and is aligned so the lead-line attaches at the box midpoint facing T.
6. No free candidate: use the first candidate and emit `layout.callout_no_space`.
The result is never written to the document.

## A7. Precision and rounding points

> **Superseded by feature 002** (`specs/002-geometry-resolution/contracts/numerics-and-text.md`): rounding is limited to the named points there, and no `libm` or `f64` is used; this section is kept for history.

Round after: each percent/fraction multiplication; each division; each `libm` result (sin, cos, sqrt) immediately to thousandths; midpoint computations as `(a + b)/2` rounded half away from zero. No rounding of authored values (≤ 3 decimals are exact).
