# Contract: Diagnostics added or changed by 002

Existing codes keep their meaning (001): `layout.cycle`, `layout.overflow`, `layout.text_overflow`, `route.overlap`, `route.crosses_element`, `anchor.coincident`, `limit.work`.

| Code | Severity | Meaning | Hint |
|---|---|---|---|
| `resolve.overflow` | error | A length or intermediate result left the permitted range (absolute value above 10⁹ thousandths). Names element and property. | Use smaller coordinates, sizes or percentages. |
| `route.marker_clearance` | warning | The final segment is shorter than the end marker. | Lengthen the final segment or choose a smaller marker size. |
| `text.font_substituted` | warning | The requested font family is not a reference family; the named reference family was used. | Use `sans` or `mono`, or accept the mapping. |

Changed:

- `route.bad_segment` (001 validation): the number of addressable segments per leg rises from 3 to 5 (`SEGMENTS_PER_LEG` in `validate/connectors.rs`), and its message and hint, the generated reference and its example change with it.
- `anchor.coincident`: now also raised when a spaced end lands within 500 thousandths of an explicit end (cannot happen by construction; kept for explicit-versus-explicit proximity).
- `layout.cycle`: now also raised by percent-of-fit and relative-reference cycles found during resolution (not only the static checks of 001).

Every code gets a reference entry and an executed example under `examples/errors/` (INV-Q4, INV-Q5).
