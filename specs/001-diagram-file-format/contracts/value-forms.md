# Contract: Value Forms, Numbers, and Units

Implements FR-011a to FR-011d, FR-016a, FR-027d.

## Numbers and units (FR-011d)

- Unit: **diagram unit** (du); 1 du = 1 px at 100%. Space is Y-down; origin top-left of the space.
- Internal type: `Len` = signed 64-bit integer count of thousandths of a du. Authored numbers have ≤ 3 decimals (`number.precision` error otherwise), magnitude ≤ 10⁷ du (`number.range`).
- Arithmetic: integer; products and quotients round half **away from zero** after each operation, at the operation, not at the end. Percent: `value = round_half_away(span × p / 100)`.
- No `NaN`/`Infinity` can exist (not representable).

## Grammar (ABNF-style)

```
value        = fixed / percent / relative / endrel / keyword
fixed        = ["-"] 1*DIGIT ["." 1*3DIGIT]
percent      = DQUOTE fixed "%" DQUOTE                      ; quoted in canonical form
relative     = DQUOTE ref [offset] DQUOTE
offset       = SP ("+" / "-") SP (fixed / token)           ; spaces required (ids may contain "-")
ref          = id ["." part *("." part)] ["@" fraction]      ; see anchors.md
token        = "$" name                                      ; theme token reference
endrel       = DQUOTE ("start" / "end") offset DQUOTE        ; connectors only, e.g. "start + 20"
keyword      = "fit" / "fill" / "auto"                       ; sizes only
fraction     = "0" / "1" / "0." 1*3DIGIT                     ; 0 to 1 inclusive
```

One reference plus one offset at most; **no arithmetic** beyond that (FR-011b). `"web.right + 16"` is the right edge of element `web` plus 16 du. The sign is always surrounded by single spaces (canonical and required), because ids and anchor names may contain `-`; `"start + 20"` is 20 du out from the start.

## Meaning of each form

| Form | Reference space | Behavior |
|---|---|---|
| fixed | The property's documented space: element `at` → parent content box; connector coordinates/waypoints → connector's owning container space | Never moves. |
| percent | Element positions/sizes: parent content box span on that axis. Connector segment: the span between the connector's two **resolved attachment points** along the axis perpendicular to the segment. | Scales with the span. |
| relative | The named element edge/anchor (resolved coordinate on the relevant axis) | Follows the reference. |
| endrel | Distance from the connector's start/end attachment point measured **along the segment's travel direction away from that end** | `"start + 20"` is 20 du out from the start; `"end - 20"` is 20 du before the end. |

Axis selection: a value used for an x property takes the x coordinate of the referenced edge/anchor; for y, the y coordinate. A reference whose anchor has no coordinate on that axis (never happens for points) is `value.axis`.

## Evaluation order and cycles (FR-011c)

Values form a dependency graph (a relative value depends on the referenced element's resolved edge, which may depend on its own relative values). Resolution is a topological evaluation; a cycle → `value.cycle` listing the ids; a reference to a missing id/anchor → `ref.unknown_*`; a depth > 64 chain → `limit.ref_depth`. Contradictory constraints (e.g. `at.x` relative to B while B's size depends on A's `at.x`) are reported as `layout.cycle`.

## Tokens

Offsets and lengths may use `$name` (e.g. `"web.right + $space.4"`), resolved from the effective token set after theme layering. Unknown token → `ref.unknown_token` with closest-name hint.

> **Amended by [005-element-anchors](../../005-element-anchors/spec.md).** Element `at` is where the element's anchor point goes (`anchor`, default center), measured from the parent's local origin, not the top-left corner of its box.
