# Contract: Routes, Jumps and Labels

Implements G-040 to G-052 and G-045 (FR-027a to FR-028b, FR-030). Space: the connector's owning container (001).

## R1. Directions

Each attachment has an outward direction `d` (unit axis vector): top = up, right = right, bottom = down, left = left, taken from the side of the resolved attachment (A2/A4). For corner, centre, and interior anchors, `d` is the dominant axis toward the other end's attachment point; ties right, bottom, left, top. Two directions are **same**, **opposite**, or **perpendicular**.

`stub = route.stub` token, default `16000`. Aligned tolerance: `500`.

## R2. Default elbow route (`route: elbow`)

Let `S`, `E` be the resolved points and `dS`, `dE` their directions. "Ahead" means `(p − anchor) · d ≥ 0` for the relevant anchor.

1. **Opposite directions, E ahead of S along dS** (`(E − S) · dS ≥ 0`): if S and E share the perpendicular coordinate (within 500) one **straight** segment; else a **Z** of 3 segments: out along `dS` to `m`, across, then along `dS` to E, where `m` is the midpoint of S and E along the main axis (P-mid). `segments` may pin `m`.
2. **Same direction**: **U** of 3 segments: out along `d` to `X = max over S, E of the coordinate along d, plus stub` (for `d` = left or up, the minimum minus stub), across, back to E.
3. **Perpendicular**: corner `C = (E.x, S.y)` if `dS` is horizontal, `(S.x, E.y)` if vertical. If `C` is ahead of S along `dS` and ahead of E along `dE`: **L** of 2 segments `S → C → E`. Otherwise see R3.
4. **Opposite directions, E behind S** (not ahead): see R3.
5. **Self-loop** (both ends on one element): U on the right side by default (G-044a) with both ends from A4; with named sides, rule 2.
6. Zero-length segments are removed and consecutive collinear segments merge. The route is always orthogonal and independent of other elements.

## R3. Infeasible entry directions (limitation, by design)

When no route of at most 3 segments can both leave along `dS` and arrive along `dE` (the perpendicular case with `C` not ahead, and the opposite case with E behind S), the default route is the **U of rule 2 taken with `d = dS`**: out along `dS` to `X` (the farther of S and E along `dS`, plus stub), across, then back along `dS`'s axis to E. It arrives at E from the side rather than along `dE`, and the diagnostic `route.entry_direction` (warning) tells the author to add a waypoint or change an anchor. Resolution never reroutes silently.

## R4. Waypoints (`via`) and segments

- Each waypoint is passed through exactly. Between consecutive points `P → Q` the route is: one segment if they share a coordinate; otherwise an L whose first segment is **perpendicular to the previous segment** (for the first leg: along `dS`). The final leg ends at E arriving along the axis of its last segment.
- `segments` entries pin or align a segment coordinate using the 001 value forms; a pin applies to the matching segment index of the default route and keeps orthogonality.
- A resolved route that crosses the interior of an element that is neither an endpoint nor an ancestor raises `route.crosses_element` (warning).

## R5. `straight` and `curve`

- `straight`: one segment `S → E`.
- `curve`: one cubic Bézier `P0 = S`, `P1 = S + dS × d`, `P2 = E + dE × d`, `P3 = E` with `d = round((|E.x − S.x| + |E.y − S.y|) / 4)` (P-div). Stored as exact control points. A point at parameter `t` (thousandths) is `round(((1000 − t)³ P0 + 3 (1000 − t)² t P1 + 3 (1000 − t) t² P2 + t³ P3) / 10⁹)` (exact integers then one division).

## J1. Jumps (`jumps` property; theme `jump.shape`, `jump.size`)

Only segments of orthogonal connectors (elbow, and straight lines that are exactly horizontal or vertical) take part. Curves and diagonal lines never hop and are never hopped.

1. Candidate crossings: a horizontal segment of connector A and a vertical segment of a different connector B meeting at a point strictly inside both segments. T-junctions, shared endpoints and collinear overlaps are excluded; collinear overlap of two connectors raises `route.overlap` (warning).
2. Who hops: the horizontal segment hops (default). If either connector sets `jumps: none` neither is changed by that connector's own side; per-connector `over` makes its segment hop, `under` makes the other hop. Where both want to hop or both want to stay down, the connector with the lexicographically smaller id hops. `jumps: none` on both: no hop.
3. Hop size `s = jump.size` (default 6000); shape `arc`, `gap` or `square`. The hop spans `[x − s/2, x + s/2]` where `x` is the crossing coordinate and `s/2` rounds P-div.
4. Hops on one segment that overlap or touch **merge** into one hop from the first start to the last end.
5. Omit a hop (no jump drawn, no warning) if its span is within `s` of a bend of the same segment's connector, within `s` of an end marker base, or overlaps a label box (L1).
6. Segments are processed in sorted order (connector id, segment index); results are independent of declaration order.

## L1. Connector labels

Each label has `position` (`start`, `middle`, `end`, or a fraction), offset `(dx, dy)` and `align`. The anchor point is the point at that fraction of the **path length** (sum of segment lengths, jumps ignored; P-frac; for curves, the point at parameter `t = f`). The label box is the text box (numerics-and-text T3) placed so that its centre (`align: centre`), left edge midpoint (`start`) or right edge midpoint (`end`) sits on the anchor point plus the offset (P-mid for halves). Label boxes appear in the resolved geometry and act as obstacles for hop omission (J1.5); overlap with other label boxes is not an error.
