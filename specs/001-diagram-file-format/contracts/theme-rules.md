# Contract: Theme Rule Language and Cascade

Implements FR-017 to FR-021, FR-018a, FR-019, FR-020, FR-020a to FR-020c.

## Rule shape

```yaml
rules:
  - select: container.card > text.title
    set:
      font.size: $font.lg
      fill: $color.text
```

`select` is one selector string; `set` is a flat map of style properties. Rules appear in diagram `styles`, theme `rules`, container `styles` (scoped), and inline element `style` (a rule with an implicit self selector).

## Selector grammar (constrained, FR-018a)

```
selector   = compound *( combinator compound )
combinator = SP / SP ">" SP                     ; descendant / direct child
compound   = [type] *("." class) ["::" slot]
type       = box / container / text / icon / svg / table / entity / callout / note / marker / legend / mindmap / topic / connector / branch / leader
```

- A compound needs a type or at least one class. `container` may be qualified by `kind` as a class (`.card`, `.panel`, `.lane`, `.group`).
- `::slot` targets a container slot (`::title`, `::header`, `::footer`, `::subtitle`, `::icon`), or a part of a box (`box::badge`, `box::zone`; feature 006).
- **Excluded**: attribute selectors, pseudo-classes, sibling combinators, `*`, `:not`, `!important`, expressions (`calc()`), `var()` (tokens use `$name`).
- **Implicit classes** the format assigns: `depth-N` (nesting depth, mind map topics and containers), `side-left`, `side-right` (mind map branches), `kind-*` for container kinds, `shape-*` for the shape of a box (`shape-cylinder`, `shape-diamond`, and so on).

## Style property vocabulary (v0.1)

`set` keys and `style` keys (flat, hyphen-free dotted names). Unknown property → `schema.unknown_property`; wrong value type → `schema.wrong_type`; `url(...)`, `expression(...)`, `javascript:` or any external reference in a value → `theme.unsafe_value` (any value containing `url(`, `expression(`, `javascript:`, `data:`, `@import`, `http:`, `https:`, `file:`, `ftp:` or `//`, ignoring whitespace and case).

| Property | Value | Applies to |
|---|---|---|
| `fill` | color or `none` | box, container, callout, topic (later) |
| `stroke` | color or `none` | box, container, connector |
| `stroke.width` | length ≥ 0 | box, container, connector |
| `stroke.style` | `solid` / `dashed` / `dotted` | box, container, connector |
| `radius` | length ≥ 0 | box (rounded), container |
| `opacity` | number 0 to 1 | all |
| `font.family` | string (generic keyword or name) | text-bearing elements |
| `font.size` | length > 0 | text-bearing elements |
| `font.weight` | integer 100 to 900, `normal`, `bold` | text-bearing elements |
| `text.color` | color | text-bearing elements |
| `text.align` | `start` / `center` / `end` | text-bearing elements |
| `text.valign` | `top` / `middle` / `bottom` | text-bearing elements |
| `line.height` | number > 0 | text-bearing elements |
| `padding`, `gap`, `margin` | length or `[t, r, b, l]` (padding, margin) | container defaults |
| `align` | `start` / `center` / `end` / `stretch` | container defaults |
| `justify` | `start` / `center` / `end` / `space-between` / `space-around` | container defaults |
| `marker.size` | length > 0 | connector |
| `cardinality.notation` | `crowfoot` / `uml` | connector (feature 008) |
| `max-width` | length > 0 or `$size.*` | table, entity, `::column` (feature 008) |
| `width.share` | `all`, `none` or a group name | table, entity (feature 008) |
| `column.width` | `fit` / `fill` / length > 0 | `::column` (feature 008) |
| `min-width` | length > 0 | `::column` (feature 008) |
| `wrap.chars` | text: extra characters to break after | `::column` (feature 008) |
| `wrap.priority` | whole number >= 0 or `none` | `::column` (feature 008) |
| `jump.shape` | `arc` / `gap` / `square` | connector |
| `jump.size` | length > 0 | connector |
| `route.radius` | length >= 0 | connector (feature 003: rounds orthogonal bends; accepts `$radius.*`; default 0; derived `corners` geometry) |
| `route.stub` | length > 0 | connector (how far a route leaves an end before turning; default 16) |

**Color syntax**: `#rgb`, `#rrggbb`, `#rrggbbaa` (lower- or upper-case, canonical lower-case), the keywords `none` and `transparent`, or a `$color.*` token. No named CSS colors, no functions (`rgb()`, `hsl()`), so two tools agree on every value. **Length** is a number in diagram units, or a `$space.*`/`$stroke.*`/`$radius.*` token.

Selector parts `::column`, `::header`, `::row`, `::cell` and `::key` style the parts of a `table` or `entity` (feature 008), and `::badge` their cell badges.

Later features add properties as minor versions. Callout properties (`callout.*`, `leader.*`) are listed in the generated properties reference.

## Specificity

A tuple compared lexicographically: (`#id` count is not available) → ( class count, type count, slot count, combinator count ). Higher wins. Equal → later rule wins (extends order, then document order).

## Cascade (FR-019, FR-020b)

Layers, least → most local:

1. **L1** built-in + extended themes, in `theme:` list order (later entries override earlier).
2. **L2** diagram `styles`.
3. **L3** container-scoped `styles`, outermost container first; a nearer ancestor wins over a farther one.
4. **L4** element inline `style`.

**The more local layer always wins regardless of specificity.** Within one layer: specificity, then source order. Per property: winner for that property only (properties merge).

### Inheritance

Inherited (from nearest ancestor): `font.family`, `font.size`, `font.weight`, `text.color`, `text.align`, `line.height`. Not inherited: everything else (fill, stroke, padding, radius, …). Tokens resolve after layering, so a later layer can redefine a token and affect earlier rules.

## Tokens

Namespaces: `color.*`, `font.*`, `space.*`, `stroke.*`, `radius.*`, `marker.*`, `jump.*`, `slot.*`. Token values may reference another token (`$name`), cycles → `theme.token_cycle`. Overriding order = same as cascade layers.

## Theme `extends` (FR-020)

`theme: [boxscape/default@1, ./acme.theme.yaml]` merges left to right (feature 003: `boxscape/default@1` is always the implicit first entry, so naming it is optional and naming it later has no effect); the theme's own tokens/rules override everything it extends. Depth ≤ 8 (research R9). Cycles → `theme.cycle`. Unknown theme/class/token → `ref.unknown_*` with a nearest-name hint (FR-021).

## Built-in themes (FR-020a)

Feature 003 replaced the first three built-ins (`light`, `dark`, `mono`; now rejected with `ref.retired_theme`) with `boxscape/default@1` plus the token-only overrides `compact@1`, `vivid@1` and `night@1`; see `specs/003-modern-themes/contracts/builtin-themes.md` for the current list and rules. Immutable per version: changing appearance requires a new `@N`. They define at minimum: all tokens, rules for every element type and container kind, connector defaults (elbow, jumps `over` rule per algorithms.md), end-marker sizing, callout shapes, cardinality notation (`crowfoot`), and the slot layouts for `group`, `card`, `panel`, `lane`.

## Slot layouts (FR-015)

In `containers:` a theme sets, per kind and slot: `placement` (`top-left|top|top-right|left|bottom|…` or `border`), `size`, `align`, `padding`, `gap`, `direction`. It cannot create or remove slots; unknown slot → `theme.unknown_slot`.
