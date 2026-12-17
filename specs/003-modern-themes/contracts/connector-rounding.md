# Contract: Connector corner rounding

**Property**: `route.radius`, a length ≥ 0 (default 0), on connectors, via theme rule, diagram style, container-scoped style or inline `style`. Not inherited.

**Applies to** every vertex of a resolved orthogonal path (elbow, steered, pinned, waypoint and self-loop routes) whose two adjacent segments are both axis-aligned and non-zero in length. Everything else stays sharp: curve routes, straight routes, vertices next to a diagonal segment.

**Algorithm** (all values integer thousandths; `⌊x/2⌋` floors):

For vertex `i` with incoming segment length `Lin`, outgoing `Lout`, `r = route.radius`:

1. `half_in = ⌊Lin/2⌋`, `half_out = ⌊Lout/2⌋`.
2. `free_in` = distance from the vertex back to the nearest hop edge on the incoming segment, or `Lin` if none; `free_out` likewise forward on the outgoing segment.
3. For the last vertex, `half_out` is further limited to `Lout − marker clearance` if a marker is at the end (and for the first vertex, `half_in` to `Lin − clearance` at the start).
4. `d = min(r, half_in, half_out, free_in, free_out)`. If `d ≤ 0` no corner is emitted.
5. `from = vertex − d·u_in` (back along the incoming direction), `to = vertex + d·u_out`, `control = vertex`.

**Published**: `connectors.<id>.corners`: `[{ "bend": i, "from": P, "control": P, "to": P }]`, ordered by `bend`; the key is omitted when no vertex rounds. `path` is unchanged. The curve a renderer draws between `from` and `to` is the quadratic Bézier `B(t) = (1−t)²·from + 2(1−t)t·control + t²·to`; evaluating it for a given `t` follows the 002 rounding rules.

**Guarantees**:
- `route.radius: 0` or unset: output byte-identical to 002 (no `corners` key).
- Corners never overlap: for adjacent vertices `d_i + d_{i+1} ≤ segment length` because each is at most half.
- A corner never touches a hop span.
- Marker position and direction are unchanged.

**Diagnostics**: negative or non-numeric radius → existing `schema.wrong_type`. No new warnings (a clamped radius is normal).

**Fixtures** (hand-derived, to be written test-first): single elbow with room; radius larger than half the segment; two adjacent bends with a short middle segment; bend beside a hop; radius 0; curve route with radius set; self-loop; marker at a short final segment.
