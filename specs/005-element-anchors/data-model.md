# Data Model: Element Anchors and Default Sizing

## `Place` (new enum)

`start | center | end`, serialised lowercase. `Place::ALL` lists them in documentation order. Not `#[non_exhaustive]`-extensible without a MAJOR format change; marked `#[non_exhaustive]` per project rule.

## `Element.anchor`

`anchor: Option<[Place; 2]>` on every `Element` (box, text, container). Order: horizontal, vertical. Canonical key order: directly after `at` (before `size`). Absent means `[center, center]`; a written value is preserved verbatim. Slot elements are anonymous and carry no `at`, so `anchor` on a slot element is rejected (`schema.unknown_property` with the hint that slot elements have no placement).

JSON Schema: `{"type": "array", "prefixItems": [{"enum": ["start","center","end"]}, {…}], "minItems": 2, "maxItems": 2}`; default documented as `["center","center"]`.

## Tokens: namespace `size`

| Token | Kind | Default theme | `compact` | Purpose |
|---|---|---|---|---|
| `size.box.width` | size (number or `fit`) | `160` | `120` | Width of a box with no `size`. |
| `size.box.height` | size (number or `fit`) | `fit` | (inherits) | Height of a box with no `size`. |

`tokens.rs`: `NAMESPACES` gains `"size"`. `check_definition`: a `size.*` value is a non-negative number or the text `fit`; otherwise `schema.wrong_type` with a hint listing the allowed forms. The token catalogue gets two entries so the token listing, doc coverage and `$size.box.width` references work. Kind name in the listing: `size`.

## Resolved geometry

`ElementGeometry.origin: Option<Point>`: container only, diagram space, the point that child coordinate `[0, 0]` refers to. Equals `content.x, content.y` unless the container pans on that axis.

## Engine state (internal)

No new `Rule` variant is added; instead `rule()` returns `Rule::Fixed(v)` for defaults and the stretch test (`cross_unset`) additionally checks `node.el.size.is_none()` on that axis. New quantity `Q::Pan(axis)`: `−lo`, the shift of a fit container's local origin from its content-box corner.

## Built-in theme documents

`default@1`, `compact@1`, `vivid@1`, `night@1`. `default-v2.theme.yaml` → `default.theme.yaml` (version 1), `compact-v2.theme.yaml` → `compact.theme.yaml` (version 1); `BASE = "boxscape/default@1"`; `RETIRED` hints name `@1`.
