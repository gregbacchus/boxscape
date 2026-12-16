# Contract: Theme Rule Language and Cascade

Implements FR-017 to FR-021, FR-018a, FR-019, FR-020, FR-020a to FR-020c.

## Rule shape

```yaml
rules:
  - select: container.card > text.title
    set:
      font.size: $font-lg
      fill: $colour-text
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
- `::slot` targets a container slot (`::title`, `::header`, `::footer`, `::subtitle`, `::icon`).
- **Excluded**: attribute selectors, pseudo-classes, sibling combinators, `*`, `:not`, `!important`, expressions (`calc()`), `var()` (tokens use `$name`).
- **Implicit classes** the format assigns: `depth-N` (nesting depth, mind map topics and containers), `side-left`, `side-right` (mind map branches), `kind-*` for container kinds.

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

Inherited (from nearest ancestor): `font.family`, `font.size`, `font.weight`, `text.colour`, `text.align`, `line.height`. Not inherited: everything else (fill, stroke, padding, radius, …). Tokens resolve after layering, so a later layer can redefine a token and affect earlier rules.

## Tokens

Namespaces: `colour.*`, `font.*`, `space.*`, `stroke.*`, `radius.*`, `marker.*`, `jump.*`, `slot.*`. Token values may reference another token (`$name`), cycles → `theme.token_cycle`. Overriding order = same as cascade layers.

## Theme `extends` (FR-020)

`theme: [boxscape/light@1, ./acme.theme.yaml]` merges left to right; the theme's own tokens/rules override everything it extends. Depth ≤ 8 (research R9). Cycles → `theme.cycle`. Unknown theme/class/token → `ref.unknown_*` with a nearest-name hint (FR-021).

## Built-in themes (FR-020a)

`boxscape/light@1`, `boxscape/dark@1`, `boxscape/mono@1`. Immutable per version: changing appearance requires a new `@N`. They define at minimum: all tokens, rules for every element type and container kind, connector defaults (elbow, jumps `over` rule per algorithms.md), end-marker sizing, callout shapes, cardinality notation (`crowfoot`), and the slot layouts for `group`, `card`, `panel`, `lane`.

## Slot layouts (FR-015)

In `containers:` a theme sets, per kind and slot: `placement` (`top-left|top|top-right|left|bottom|…` or `border`), `size`, `align`, `padding`, `gap`, `direction`. It cannot create or remove slots; unknown slot → `theme.unknown_slot`.
