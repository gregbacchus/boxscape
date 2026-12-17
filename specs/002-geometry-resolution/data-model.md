# Data Model: Resolved Geometry

All lengths are `Num` (thousandths of a diagram unit), serialised as in 001 (canonical decimals, up to 3 places). Maps are ordered by id (byte order). Nothing here is stored in a diagram file (FR-016a).

## Resolution

| Field | Type | Notes |
|---|---|---|
| `schema_version` | string | `"1"` |
| `geometry` | ResolvedGeometry | present on success |
| `diagnostics` | list of Diagnostic | warnings on success; all errors on failure (then no `geometry`) |

## ResolvedGeometry

| Field | Type | Notes |
|---|---|---|
| `canvas` | Rect | the canvas rectangle, computed per `contracts/layout.md` L9 (content bounds plus `space.canvas`, or the fixed `canvas.size`) |
| `elements` | map id → ElementGeometry | every element |
| `connectors` | map id → ConnectorGeometry | every connector |

## ElementGeometry

| Field | Type | Notes |
|---|---|---|
| `box` | Rect | position in the parent's content box and size |
| `abs` | Rect | position in diagram space |
| `content` | Rect | content box in diagram space (inside padding and reserved slots) |
| `slots` | map slot name → SlotGeometry | non-empty or reserved slots only |
| `text` | TextBox, optional | label or text content |
| `clipped` | bool | `clip` set |
| `anchors` | map anchor name → Point | the element's published anchors (G-030) |

## TextBox

`at` (Point: top-left of the block in diagram space), `lines` (list of `{ text, x, y, width }`, offsets within the block), `width`, `height`, `font` (resolved reference family, with `-bold` for the bold table), `substituted` (bool, true when the requested family was mapped).

SlotGeometry: `{ box, text? }` where `box` is the band rectangle in diagram space and `text` the slot content's TextBox.

## ConnectorGeometry

| Field | Type | Notes |
|---|---|---|
| `owner` | id or `root` | owning container (space of `path`) |
| `start`, `end` | Attachment | resolved point and exit/entry direction |
| `path` | list of Segment | orthogonal or straight; or one `curve` |
| `hops` | list of Hop | on orthogonal segments only |
| `markers` | `{ start?, end? }` of MarkerOutline | |
| `labels` | list of LabelBox | |
| `corners` | list of Corner, optional | feature 003: `{ bend, from, control, to }` per rounded bend; omitted when empty; `schema_version` stays `"1"` |

Attachment: `point`, `side` (`top|right|bottom|left`), `fraction` (resolved, after spacing), `spaced` (bool: placed by even spacing).

Segment: `{ from, to }` (axis-aligned or one straight diagonal); Curve: `{ p0, p1, p2, p3 }` exact cubic control points.

Hop: `{ segment, at, size, shape, merged }`; `at` is the span start and end along the segment.

LabelBox: `{ text, box, position }`.

MarkerOutline: `{ marker, parts, base }` where `parts` is a list of `polygon`, `polyline` or `circle` primitives in diagram space (points or centre and radius) and `base` is the point where a renderer ends the visible line. A `polygon` and a `circle` carry `fill` (`line`: filled with the stroke colour, `none`: outline only); a `polygon` of the `soft` marker also carries `join: round`.

Rect `{ x, y, w, h }`, Point `{ x, y }`.

## Relationships and rules

- Every `elements` key is an element id of the validated diagram; every `connectors` key a connector id. No other keys.
- `abs` equals `box` offset by the parent chain; `content` lies within `box`.
- Auto-laid-out siblings do not overlap (INV-M5); explicitly positioned overlap is allowed and reported.
- `fraction` values of unspaced ends equal the authored fraction; shared points have equal `fraction` and equal `point`.
- On failure the result has diagnostics only and no `geometry` (all or nothing).
