# Contract: Routes, Jumps and Labels

Implements G-040 to G-052 and G-045 (FR-027a to FR-028b, FR-030). Space: the connector's owning container (001).

## R1. Directions

Each attachment has an outward direction `d` (unit axis vector): top = up, right = right, bottom = down, left = left, taken from the side of the resolved attachment (A2/A4). For corner, center, and interior anchors, `d` is the dominant axis toward the other end's attachment point; ties right, bottom, left, top. Two directions are **same**, **opposite**, or **perpendicular**.

`stub = route.stub` token, default `16000`. Aligned tolerance: `500`.

## R2. Default elbow route (`route: elbow`)

There is **no limit on the number of segments**. The default route always leaves S along `dS` and arrives at E traveling opposite to `dE` (so it enters through the attached side), is orthogonal, and does not depend on any other element. Its length follows from the geometry; the rules below need at most five segments.

Let `S`, `E` be the resolved points and `dS`, `dE` their directions. "Ahead" means `(p − anchor) · d ≥ 0` for the relevant anchor. `A = S + dS × stub` and `B = E + dE × stub` are the **stub points**.

1. **Opposite directions, E ahead of S along dS** (`(E − S) · dS ≥ 0`): if S and E share the perpendicular coordinate (within 500) one **straight** segment; else a **Z** of 3 segments: out along `dS` to `m`, across, then along `dS` to E, where `m` is the midpoint of S and E along the main axis (P-mid). `segments` may pin `m`.
2. **Same direction**: **U** of 3 segments: out along `d` to `X`, across, back to E, where `X` is the larger of S and E along `d` (the smaller for left or up), plus `stub` outward.
3. **Perpendicular, simple**: corner `C = (E.x, S.y)` if `dS` is horizontal, `(S.x, E.y)` if vertical. If `C` is ahead of S along `dS` and ahead of E along `dE`: **L** of 2 segments `S → C → E`.
4. **Perpendicular, otherwise**: 4 segments `S → A → K → B → E` where `K` takes the coordinate of `A` along `dS`'s axis and the coordinate of `B` along `dE`'s axis.
5. **Opposite directions, E behind S**: 5 segments `S → A → (A on the lane) → (B on the lane) → B → E`, where the lane is the perpendicular coordinate `L = round((A.perp + B.perp) / 2)` (P-mid), or `S.perp + stub` (positive axis direction) when `A.perp = B.perp`.
6. **Self-loop** (both ends on one element): rule 2 on the right side by default (G-044a) with both ends from A4; with named sides, the rules above apply.
7. Zero-length segments are removed and consecutive collinear segments merge. Segments are indexed from 0 from S; `segments` entries address that index.

There is no diagnostic for the number of segments: a route that is long is the result of the anchors the author chose. Authors steer with waypoints and segment coordinates (R4).

## R4. Waypoints (`via`) and segments

- Each waypoint is passed through exactly. Between consecutive points `P → Q` the route is: one segment if they share a coordinate; otherwise an L whose first segment is **perpendicular to the previous segment** (for the first leg: along `dS`). The final leg ends at E arriving along the axis of its last segment.
- `segments` entries pin or align a segment coordinate using the 001 value forms; a pin applies to the matching segment index of the route (after waypoints and simplification) and keeps orthogonality: the segment's perpendicular coordinate is replaced and its neighbors lengthen or shorten. The **first and last** segments stay on their attachments, so a pin on them (or on a segment index that does not exist or is diagonal) has no effect. `start + n` and `end - n` measure from the start or end point on the pinned axis; fixed and percent values are in the owning container's space.
- The **owning container** is the nearest common *proper* ancestor of the two attached elements (the diagram root if none); a self-loop's owner is the element's parent.
- `route.crosses_element` considers every element except the two endpoints, their ancestors and (amended by 005 FR-057) containers, which a connector may cross freely; curves are not checked; a segment that only touches an element's edge does not cross it.
- `route.overlap` is raised once per pair of connectors with orthogonal segments on the same line that share a positive length.
- A resolved route that crosses the interior of a non-container element that is neither an endpoint nor an ancestor raises `route.crosses_element` (warning).

## R5. `straight` and `curve`

- `straight`: one segment `S → E`.
- `curve`: one cubic Bézier `P0 = S`, `P1 = S + dS × d`, `P2 = E + dE × d`, `P3 = E` with `d = round((|E.x − S.x| + |E.y − S.y|) / 4)` (P-div). Stored as exact control points. A point at parameter `t` (thousandths) is `round(((1000 − t)³ P0 + 3 (1000 − t)² t P1 + 3 (1000 − t) t² P2 + t³ P3) / 10⁹)` (exact integers then one division).

## J1. Jumps (`jumps` property; theme `jump.shape`, `jump.size`)

Only segments of orthogonal connectors (elbow, and straight lines that are exactly horizontal or vertical) take part. Curves and diagonal lines never hop and are never hopped.

1. Candidate crossings: a horizontal segment of connector A and a vertical segment of a different connector B meeting at a point strictly inside both segments. T-junctions, shared endpoints and collinear overlaps are excluded; collinear overlap of two connectors raises `route.overlap` (warning).
2. Who hops, per crossing of connectors A (horizontal segment) and B (vertical segment), by the `jumps` values (`auto` when unset; `auto` behaves as the default; `none`, `over`, `under`):
   - default (both `auto`): A hops over B.
   - Either connector `none`: no hop at this crossing (`none` means the connector neither hops nor is hopped).
   - `over` means "my segment hops over the other"; `under` means "the other hops over mine".
   - If exactly one side asks for a result (the other is `auto`): that request decides (A `over` or B `under` → A hops; A `under` or B `over` → B hops).
   - If both ask and agree (A `over` with B `under`, or A `under` with B `over`): that outcome.
   - If both ask and conflict (both `over` or both `under`): the connector with the lexicographically smaller id hops.
3. Hop size `s = jump.size` (default 6000); shape `arc`, `gap` or `square`. The hop spans `[x − s/2, x + s/2]` where `x` is the crossing coordinate and `s/2` rounds P-div.
4. Hops on one segment that overlap or touch **merge** into one hop from the first start to the last end.
5. Omit a hop (no jump drawn, no warning) if the distance from its span to any bend (interior vertex) of the hopping connector is less than `s`, if the distance to one of that connector's end marker base points is less than `s`, or if its span passes through the interior of any label box (L1). Omission happens before merging (rule 4). `s` is the hopping connector's own `jump.size`; `jump.shape` defaults to `arc`.
7. Hop spans are coordinates along the hopping segment's axis in the owning container's space of the hopping connector (like its path); crossings themselves are found in diagram space.
6. Segments are processed in sorted order (connector id, segment index); results are independent of declaration order.

## L1. Connector labels

Each label has `position` (`start`, `middle`, `end`, or a fraction), offset `(dx, dy)` and `align`. The anchor point is the point at that fraction of the **path length** (sum of segment lengths, jumps ignored; P-frac; for curves, the point at parameter `t = f`). The label box is the text box (numerics-and-text T3) placed so that its center (`align: center`), left edge midpoint (`start`) or right edge midpoint (`end`) sits on the anchor point plus the offset (P-mid for halves). Label boxes appear in the resolved geometry and act as obstacles for hop omission (J1.5); overlap with other label boxes is not an error.

## L12. Badges (feature 006)

A connector end whose attachment point lies inside a badge of the same element stops at the badge's outline: it moves along the side's outward normal from the attachment point to the first point on the pill's outline (the pill is a rectangle with a corner radius clamped to half its short side). The published attachment's side and fraction, the spacing of ends along the side, and the element's `anchors` are unchanged. A badge is an obstacle of its own element: a route that crosses another element's badge raises `route.crosses_element` naming the element and the badge position; ends attached to the element and its ancestors are exempt.
