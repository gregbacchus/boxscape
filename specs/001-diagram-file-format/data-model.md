# Data Model: Diagram File Format

Phase 1 output. Describes entities, concrete property names, validation rules, and relationships. Property names are the **proposed v0.1 spelling** and are generated into JSON Schema from the Rust types (the generated schema in `schemas/` is the authority; this document describes intent). Requirement references use spec IDs.

> **Scope**: this document describes the whole format. Feature 001 delivers `box`, `container`, `text`, `connector`, the header, themes, and the diagnostics model. `table`/`entity` (003), `callout`/`note`/`marker`/`legend` (004), `mindmap`/`topic`, `icon`/`svg` and icon libraries (005) are added by later features as minor format versions.

## Conventions

- File extension: `.boxscape.yaml`. Media type / syntax: restricted YAML subset (contracts/yaml-subset.md).
- **IDs**: `^[A-Za-z][A-Za-z0-9_-]{0,63}$`, unique **diagram-wide** across all elements, connectors and slots' content elements; table and entity row and column ids are unique within their element (feature 008). The characters `.`, `@`, `+`, and `%` are reserved as separators in reference strings and are never valid in ids. Ids are author-assigned and stable (FR-004).
- **Lengths**: decimal numbers, ≤ 3 decimal places; internal type `Len` (thousandths).
- **Property names**: lowercase; compound element properties use a hyphen (`min-size`, `max-size`); style and token names use dots (`font.size`, `space.2`) as in contracts/theme-rules.md.
- **Collections in canonical form**: maps keyed by id (ascending); `class` sorted; order-significant lists (`theme`, `rules`, `styles`, `via`) keep authored order (contracts/yaml-subset.md).
- **Value forms** (FR-011a): fixed number | `"N%"` | `"ref.anchor ± offset"` | `"start ± N"` / `"end ± N"`; see contracts/value-forms.md.
- **Maps keyed by id** are emitted in ascending id order; **properties** in the declared order below (FR-002, FR-003).
- Unknown properties: rejected in the same major+minor, ignored with a warning when the document's minor version is newer than the tool's (FR-006).

## Diagram (root) — FR-007, FR-007a, FR-007b

| Property | Type | Notes |
|---|---|---|
| `boxscape` | string `"MAJOR.MINOR"` | Required. Unsupported major → `version.unsupported`. |
| `title` | string | Optional; warning `meta.no_title` if absent. |
| `description` | string | Optional; accessible text. |
| `source` | absolute http(s) URL | Optional; rejected if malformed (`meta.bad_source`). |
| `theme` | list of theme refs | Ordered extends list (FR-020). Built-in names `boxscape/default@1` (always the implicit first entry), `boxscape/compact@1`, `boxscape/vivid@1`, `boxscape/night@1` (feature 003; `light`, `dark` and `mono` are retired, `ref.retired_theme`), or relative paths starting `./` without any `..` segment (e.g. `./acme.theme.yaml`) resolved through the `Resolver` at the edge. |
| `tokens` | map name → value | Diagram-level token overrides. Names `^(color\|font\|space\|stroke\|radius\|marker\|jump\|slot)\.[a-z0-9.-]+$`; values are a color (contracts/theme-rules.md), a length, a number, or a string; the value type must match the namespace (`color.*` → color, `space.*`/`stroke.*`/`radius.*` → length). |
| `styles` | list of rules | Diagram-level stylesheet (FR-020b layer 2). |
| `canvas` | `{ size?, background? }` | `size`: `auto` (default; content bounds plus the `space.canvas` token) or `[w, h]` fixed lengths ≥ 0; `background`: color or `transparent`. |
| `elements` | map id → Element | Root-space elements. |
| `connectors` | map id → Connector | All connectors live here (flat); coordinate space = owning container (FR-011d). |

## Element (common) — FR-009, FR-009a, FR-011

| Property | Type | Notes |
|---|---|---|
| `type` | enum | `box`, `container`, `text`, `icon`, `svg`, `table`, `entity`, `callout`, `note`, `marker`, `legend`, `mindmap`, `topic` |
| `class` | list of strings | Style classes; sorted in canonical form. |
| `name` | string | Human-readable. |
| `description` | string | Accessible text (never affects geometry). |
| `shape` | enum | `box` only: `rectangle` (default), `rounded`, `ellipse`, `diamond`, `cylinder` (FR-008a). |
| `text` | string | Text content for `box` and `text` elements; multi-line allowed; alignment and wrapping come from style properties (`text.align`, `text.valign`, FR-010). |
| `at` | `[x, y]` value forms | Position in parent content box. Absent in auto-layout flow. |
| `size` | `[w, h]` | Each: number ≥ 0, `"N%"`, `fit`, `fill`. |
| `min-size`, `max-size` | `[w, h]` | Optional clamps; numbers ≥ 0 or `"N%"`; `min-size` ≤ `max-size` per axis (`schema.bad_value`). |
| `margin` | length or `[t,r,b,l]` | Token refs allowed (`$space-2`). |
| `order` | integer | Flow order within auto-layout parent; default 0; ties by id. |
| `z` | integer | Paint order within parent; default 0; ties by id. |
| `place` | `auto` | Callouts only (FR-030h). |
| `meta` | map | Free-form, never affects rendering. |
| `style` | map | Inline overrides (layer 4); same property vocabulary as rules. |

Element types owned by later features (`icon`, `svg`, `table`, `entity`, `callout`, `note`, `marker`, `legend`, `mindmap`, `topic`) and the `icon` property are rejected by feature 001 with `schema.bad_enum` and a hint naming the feature that adds them.

## Container — FR-012 to FR-016, FR-015a

Extra properties for `type: container`:

| Property | Type | Notes |
|---|---|---|
| `kind` | `group` \| `card` \| `panel` \| `lane` | Selects the slot set (FR-015a). Default `group`. |
| `layout` | `{ mode, direction?, gap?, align?, justify?, columns?, wrap? }` | `mode`: `none`, `stack`, `flow`, `grid`. |
| `padding` | length or `[t,r,b,l]` | |
| `clip` | bool | FR-014a. Default false. |
| `slots` | map slot-name → Element or text | Allowed names per `kind`: group {title, body-implicit}, card {header, footer}, panel {title, subtitle}, lane {header}; every kind also allows an `icon` slot (accepted from feature 005; rejected by 001 with a hint). `body` is the `children`. Unknown slot → `slot.unknown`. |
| `children` | map id → Element | The body content. |
| `styles` | list of rules | Layer 3 stylesheet, applied to descendants only (contracts/theme-rules.md). |

Slot content is text (shorthand for a text element) or an element mapping; slot elements are **anonymous** (no id) and are addressed through the slot itself (`card.header`). Layout consistency: `grid` requires `columns` (≥ 1) and `columns` is only valid for `grid`; `direction` only for `stack` and `flow`; `wrap` only for `stack` (`schema.bad_value` / `schema.missing_property`).

Slot sets per FR-015a: `group` (title, body), `card` (header, body, footer), `panel` (title, subtitle, body), `lane` (header, body); plus `icon` on all. The model exposes `body` as `children`, so `slots` never contains `body`.

## Table and Entity — FR-031 to FR-033

- **Table**: `columns` (list of `{ id, width: number|fit|fill, align, header? }`), `header` (map col-id → cell), `rows` (map row-id → map col-id → Cell). **Cell** = text string or `{ text, icon?, badge? }` (FR-031a).
- **Entity**: a Table with ERD semantics: `columns` are `{ id (=column name), type, key: pk|fk|unique|none, nullable: bool, references?: "entity.column" }`; `references` must name an existing entity column (`erd.unknown_column`); duplicate column ids → `erd.duplicate_column`.
- Row addressing: `entityId.rows.<rowId>` (for entities `rowId` = column id) with side anchors `left`/`right` and midpoint default (FR-031a).

## Connector — FR-022 to FR-030

| Property | Type | Notes |
|---|---|---|
| `from`, `to` | Attachment string | `id[.slot\|row-path][.anchor][@fraction]`, e.g. `web.right`, `web.top@0.3`, `users.rows.email.right`, `db.ellipse@45` (FR-023–FR-025a) |
| `route` | `{ style: elbow\|straight\|curve, via?, exit?, enter?, segments? }` | `via`: waypoints `[x, y]` (value forms). `segments`: map index → value form (pins segment coordinate; FR-027d). |
| `ends` | `{ from?: marker, to?: marker }` | Markers from the catalog (FR-029a) and cardinality (`crowfoot-one`, …). |
| `cardinality` | `{ from?, to?, notation?: crowfoot\|uml }` | FR-033, FR-033a. |
| `line` | via classes; inline `style` | dash, weight, color. |
| `labels` | list of `{ text, at: start\|mid\|end\|"0.35", offset?, align? }` | FR-030. List order is significant only for ties; sorted by (`at`, text). |
| `jumps` | `none` \| `over` \| `under` | Default from theme (FR-028a). |

## Callout / Note / Marker / Legend — FR-030a to FR-030j

- **Callout**: `text`, optional `icon`, `leader`: `{ target, route?, ends? }` where `target` is an Attachment, a connector fraction (`conn-id@0.4`), or a free point `[x, y]`. `place: auto` opt-in; `at` otherwise.
- **Note**: callout without `leader`.
- **Marker**: `{ number: string, target }` — small badge attached at the target.
- **Legend**: `{ group?: string }` lists matching marker notes ordered by marker number; `note`s carry `marker: "3"` to link.

## Mind map — FR-034 to FR-034b

- **`mindmap`**: root element with `topic` as its `children`, `branch` classes applied automatically.
- **Topic**: `text`, `side: left\|right` (first-level only), `children` (map id → topic), optional `at` override. Implicit classes: `depth-N`, `side-left`, `side-right`; branch connectors are implicit and styled via type `branch`.

## Icons and custom objects — FR-035 to FR-036, FR-025a/b

- `icon: "lucide:server"` (library `lib:name`, versioned by the document's `icons` table or latest pinned built-in).
- **`svg`** element: `source` (`inline: "<svg…>"` or `file: ./x.svg` resolved by the edge), `fit: contain|stretch`, `anchors` (map name → `[x, y]` in `viewBox` space, or `{ edge, from, to }` ranges). Default anchors: box + ellipse families (FR-025a). Unsafe content rejected (`svg.unsafe`).

## Theme — FR-017 to FR-021

| Property | Type | Notes |
|---|---|---|
| `theme` (header) | string | Theme name. |
| `version` | integer | Built-in themes are immutable per version (FR-020a). |
| `extends` | list of refs | Later overrides earlier. Cycle → `theme.cycle`. |
| `tokens` | map | `color.*`, `font.*`, `space.*`, `stroke.*`, `radius.*`, `marker.*`, `jump.*`. |
| `rules` | list of `{ select, set }` | `select` per contracts/theme-rules.md; `set` is a flat property map. |
| `containers` | map kind → slot layouts | Slot placement/size/align/padding/gap/direction (FR-015); cannot add/remove slots. |

## Validation rules (summary; full catalog in contracts/errors.md)

- Reference integrity: every `from`/`to`/`target`/`ref`/class/token/icon exists (`ref.*`).
- Uniqueness: ids diagram-wide (`id.duplicate`); marker numbers (warning).
- Geometry: no non-finite or out-of-range numbers; sizes ≥ 0; percent values in range; unresolvable or cyclic relative references (`value.cycle`, `value.unresolvable`, FR-011c).
- Layout: unresolvable size cycles (`layout.cycle`, FR-016); overflow warnings (`layout.overflow`).
- Structure: slots valid for `kind`; table cell/rows/columns consistent; ERD keys valid.
- Limits: `limit.*` (research R9).
- Safety: SVG scripts/external refs rejected; URLs restricted to http(s); text escaped at output.

## State / lifecycle

Document lifecycle: `bytes → Node tree (parse, subset check) → Model (deserialize) → References resolved (edge) → Validated (diagnostics) → Canonical text (emit)`. Resolution to geometry is a separate, later stage (increments 4+ in plan.md) and never writes back into the document (FR-016a).
