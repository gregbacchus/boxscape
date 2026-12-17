# Contract: Built-in themes

1. **Names and pinning.** Exactly `boxscape/default@1`, `boxscape/compact@1`, `boxscape/vivid@1`, `boxscape/night@1` (plus `gradient@1` only if feature P3 ships). Each is pinned by content hash; a change requires `@2`.
2. **Implicit base.** Every theme stack is resolved as `[boxscape/default@1] ++ diagram.theme`, de-duplicated by reference (first occurrence wins). Naming `default` later therefore has no effect, and a stack with no `theme` key resolves to the default alone. There is no way to opt out.
3. **Overrides are token-only.** `compact`, `vivid`, `night` contain `tokens:` only: no `rules`, no `containers`, no `extends`. Allowed namespaces: compact `space, radius, stroke, font(not font.base), marker, jump`; vivid and night `colour`.
4. **Token names are a stable set.** Every palette-bearing built-in defines the same colour token names as `default`; overrides change values only. A test compares token name sets.
5. **Contrast.** Each `colour.ink.<hue>` on `colour.fill.<hue>` has ratio ≥ 4.5; `colour.text` on `colour.canvas` and `colour.container.fill` has ratio ≥ 4.5, and on `colour.fill.grey` in default and default+night (not default+vivid: its grey fill is mid-tone with white ink, and a fill cannot give both white and dark text 4.5; boxes use `ink.grey`, see research R9a).
6. **Unstyled elements.** Box: fill `grey`, no stroke, radius `radius.box`. Container: 1-unit `container.line` stroke, radius `radius.container`. Connector: `route.radius = radius.connector`. Hue classes recolour a box or container by class name.
7. **Retired.** `boxscape/light@1`, `boxscape/dark@1`, `boxscape/mono@1` produce `ref.retired_theme` (error) naming `default` (light, mono) or `default` plus `night` (dark).
8. **Spacing.** Default padding and gap are at least 1.5 times the retired values (12 and 8): padding 24, gap 24.
