# Contract: End Markers

Implements G-060 and G-061 (FR-029a). The crow's-foot cardinality markers come from feature 008.

## M1. Marker space

Each marker is defined in **marker space**: the tip at the origin `(0, 0)`, the connector arriving from the negative x axis (pointing toward positive x at the tip), y down, coordinates in thousandths of the marker size `s`. `s` is the theme token `marker.size` of the connector (built-in themes: `8`, so `s = 8000`).

Per point, canvas coordinate = rotated and scaled marker coordinate: `round(coordinate × s / 1000)` (P-scale), then rotated by the final segment's direction (right: identity; down: `(x, y) → (−y, x)`; left: `(x, y) → (−x, −y)`; up: `(x, y) → (y, −x)`), then translated to the attachment point. Axis-aligned rotations are exact. For a diagonal segment with tangent `(dx, dy)`, compute `length = round_sqrt((dx² + dy²) × 10¹⁸, 1)`. For a scaled marker coordinate `(x, y)`, rotate to `(round((x × dx − y × dy) × 10⁹ / length), round((x × dy + y × dx) × 10⁹ / length))` using integer arithmetic and halves away from zero. This transformation also rotates the marker base, so the visible line stays on the original segment. For a curve, the final direction is the end's outward direction reversed (the arrival direction).

## M2. Catalog

Primitives: `polygon` (closed), `polyline` (open), `circle` (center, radius). `fill` is `line` (filled with the stroke color) or `none` (outline only). `base` is the point where a renderer ends the visible line. Unit lengths below are fractions of `s`.

| Marker | Parts (marker space, thousandths of `s`) | Fill | Base |
|---|---|---|---|
| `arrow` | polygon `(0,0) (−1000,−500) (−1000,500)` | line | `(−1000, 0)` |
| `arrow-open` | polygon as `arrow` | none | `(−1000, 0)` |
| `vee` | polyline `(−1000,−500) (0,0) (−1000,500)` | none | `(0, 0)` |
| `stealth` | polygon `(0,0) (−1000,−500) (−700,0) (−1000,500)` | line | `(−700, 0)` |
| `soft` | polygon as `arrow`, round joins (`join: round`) | line | `(−1000, 0)` |
| `chevron` | polyline `(−600,−500) (0,0) (−600,500)` | none | `(0, 0)` |
| `double-chevron` | polylines `(−1100,−500) (−500,0) (−1100,500)` and `(−600,−500) (0,0) (−600,500)` | none | `(0, 0)` |
| `dot` | circle center `(−500, 0)` radius `500` | line | `(−1000, 0)` |
| `circle` | circle center `(−500, 0)` radius `500` | none | `(−1000, 0)` |
| `square` | polygon `(−1000,−500) (0,−500) (0,500) (−1000,500)` | line | `(−1000, 0)` |
| `bar` | polyline `(−250,−500) (−250,500)` | none | `(−250, 0)` |
| `diamond` | polygon `(0,0) (−500,−500) (−1000,0) (−500,500)` | line | `(−1000, 0)` |
| `diamond-open` | polygon as `diamond` | none | `(−1000, 0)` |
| `exactly-one` | polylines `(−600,−600) (−600,600)` and `(−1100,−600) (−1100,600)` | none | `(0, 0)` |
| `zero-or-one` | polyline `(−600,−600) (−600,600)`, polyline `(−1000,0) (0,0)`, circle center `(−1350, 0)` radius `350` | none | `(−1700, 0)` |
| `zero-or-many` | polyline `(0,−600) (−900,0) (0,600)`, polyline `(−900,0) (0,0)`, circle center `(−1250, 0)` radius `350` | none | `(−1600, 0)` |
| `one-or-many` | polyline `(0,−600) (−900,0) (0,600)`, polyline `(−1300,−600) (−1300,600)` | none | `(0, 0)` |

Stroke weight is the connector's `stroke.width`; markers scale only with `s`, which themes derive from the line weight through tokens (001 `theme-rules.md`).

## M3. Short final segments (G-061)

The path is never shortened. If the final segment is shorter than the marker's extent along the line (the largest negative x in the table, times `s`), the marker is still placed at the end point and its outline extends back past the segment's start; the diagnostic `route.marker_clearance` (warning) is raised so the author can lengthen the segment.

## M4. Output

`MarkerOutline { marker, parts, base }` in canvas coordinates, ordered as in the table. Each polygon and circle carries the `fill` of its row, and the polygon of `soft` carries `join: round`, so a renderer needs nothing else.

## M5. Arrival direction

The direction in M1 is the direction of travel at the tip: for the end marker, from the previous path point to the end point; for the start marker, from the second path point back to the start point. A diagonal `straight` route uses the full direction vector as described in M1. A `curve` uses the reverse of the end's outward direction.
