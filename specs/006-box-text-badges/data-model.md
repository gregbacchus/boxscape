# Data Model: Box Text Zones and Badges

## Position

Enum of nine values in reading order: `top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`. Parsed from the map key; any other key is `schema.bad_enum` (FR-002). `Position::ALL` fixes the order (R3).

## Part

One text zone or one badge.

| Field | Type | Rule |
|---|---|---|
| `text` | non-empty string | required; badge: no newline (FR-011); zone: newlines allowed as today |
| `class` | list of class names | optional; same rules as an element's `class` |
| `style` | map of style properties | optional; zone allow-list and badge allow-list (R5), else `schema.unsupported_property` |

Forms: a string (`text` only) or a mapping with the keys above. Unknown mapping keys are `schema.unknown_property`.

## PartMap

An ordered map `Position -> Part`, at most nine entries, no duplicate position, never empty (FR-005). Serialized in reading order (FR-004). A plain-string value is the single-entry map `{center: …}` (text) or `{top-right: …}` (badge), with no class or style.

## Box body

`Body::Box { shape, text: Option<PartMap>, badge: Option<PartMap> }`.

Validation against the shape (FR-003, FR-007):

| Shape | `text` positions | `badge` positions |
|---|---|---|
| `rectangle`, `rounded` | all nine | eight, no `center` |
| `cylinder`, `cylinder-horizontal` | all nine | `top`, `right`, `bottom`, `left` |
| `diamond`, `ellipse` | `center` | `top`, `right`, `bottom`, `left` |

## Resolved geometry (additive, FR-021)

`ElementGeometry` gains, both skipped when empty:

- `texts: BTreeMap<String, TextBox>`: every text position that has text, `center` included, only when the box's `text` was written as a map. `text` keeps the center text as today.
- `badges: BTreeMap<String, BadgeGeometry>` where `BadgeGeometry { box: Rect, text: TextBox }`.

## Style additions

- New property `text.gap` (length at least 0, default `$space.2`, not inherited).
- New token `radius.pill` (999).
- New selector parts `badge` and `zone`.
- New built-in classes `muted`, `small`.

## Diagnostics

| Code | Severity | When |
|---|---|---|
| `schema.unsupported_position` | error | position valid by name but not accepted by the shape |
| `schema.unsupported_property` | error | style property not in the part's allow-list |
| `layout.badge_overlap` | warning | badge rectangle overlaps the box's own text block |
| `route.crosses_element` | warning (existing) | route crosses another element's badge |
| `schema.bad_enum`, `schema.bad_value` | error (existing) | unknown position key; empty value, empty map or newline in a badge |
