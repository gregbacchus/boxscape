# Contract: Built-in themes

1. **Names and pinning.** Exactly `boxscape/default@1`, `boxscape/compact@1`, `boxscape/vivid@1`, `boxscape/night@1` (plus `gradient@1` only if feature P3 ships). Each is pinned by content hash; a change requires `@2`.
2. **Implicit base.** Every theme stack is resolved as `[boxscape/default@1] ++ diagram.theme`, de-duplicated by reference (first occurrence wins). Naming `default` later therefore has no effect, and a stack with no `theme` key resolves to the default alone. There is no way to opt out.
3. **Overrides are token-only.** `compact`, `vivid`, `night` contain `tokens:` only: no `rules`, no `containers`, no `extends`. Allowed namespaces: compact `space, radius, stroke, font(not font.base), marker, jump`; vivid and night `color`.
4. **Token names are a stable set.** Every palette-bearing built-in defines the same color token names as `default`; overrides change values only. A test compares token name sets.
5. **Contrast.** Each `color.ink.<hue>` on `color.fill.<hue>` has ratio ≥ 4.5; `color.text` on `color.canvas` and `color.container.fill` has ratio ≥ 4.5, and on `color.fill.gray` in default and default+night (not default+vivid: its gray fill is mid-tone with white ink, and a fill cannot give both white and dark text 4.5; boxes use `ink.gray`, see research R9a).
6. **Unstyled elements.** Box: fill `gray`, no stroke, radius `radius.box`. Container: 1-unit `container.line` stroke, radius `radius.container`. Connector: `route.radius = radius.connector`. Hue classes recolor a box or container by class name.
7. **Retired.** `boxscape/light@1`, `boxscape/dark@1`, `boxscape/mono@1` produce `ref.retired_theme` (error) naming `default` (light, mono) or `default` plus `night` (dark).
8. **Spacing.** Default padding and gap are at least 1.5 times the retired values (12 and 8): padding 24, gap 24.

> **Amended by [005-element-anchors](../../005-element-anchors/spec.md).** While the format is in development a built-in theme may change in place at `@1` (the unstyled box is now blue and the `size.box.*` tokens exist); the content-hash pin is refreshed deliberately with each such change.
