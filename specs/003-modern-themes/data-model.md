# Data Model: Modern Built-in Themes

Contrast ratios below were computed (WCAG relative luminance) while planning; the contrast test is the authority.

## Token tables

Hues: `gray, blue, indigo, violet, green, amber, rose`. Each hue has `color.fill.<hue>` and `color.ink.<hue>` (text on that fill).

| Token | default | vivid | night |
|---|---|---|---|
| color.canvas | #ffffff | #ffffff | #0f172a |
| color.text | #1f2937 | #1f2937 | #e5e7eb |
| color.text-muted | #64748b | #475569 | #94a3b8 |
| color.line | #566681 | #475569 | #64748b |
| color.container.fill | #f8fafc | #f1f5f9 | #1e293b |
| color.container.line | #e2e8f0 | #cbd5e1 | #334155 |
| fill.gray / ink.gray | #f1f5f9 / #1f2937 (13.4) | #64748b / #ffffff (4.8) | #334155 / #f1f5f9 (9.5) |
| fill.blue / ink.blue | #dbeafe / #1e3a8a (8.5) | #2563eb / #ffffff (5.2) | #1e3a5f / #dbeafe (9.4) |
| fill.indigo / ink.indigo | #d3cbe7 / #1f2937 (9.4) | #4f46e5 / #ffffff (6.3) | #2e2f6b / #e0e7ff (9.8) |
| fill.violet / ink.violet | #ede9fe / #4c1d95 (9.2) | #7c3aed / #ffffff (5.7) | #3f2d6b / #ede9fe (9.8) |
| fill.green / ink.green | #d1fae5 / #065f46 (6.8) | #047857 / #ffffff (5.5) | #14463a / #d1fae5 (9.4) |
| fill.amber / ink.amber | #fef3c7 / #78350f (8.1) | #fbbf24 / #1f2937 (8.8) | #5a4410 / #fef3c7 (8.3) |
| fill.rose / ink.rose | #ffe4e6 / #881337 (8.0) | #e11d48 / #ffffff (4.7) | #5c1f2e / #ffe4e6 (10.3) |

(Prefixes `color.` omitted on the fill and ink rows.)

| Token | default | compact |
|---|---|---|
| space.1 | 4 | 2 |
| space.2 | 8 | 4 |
| space.3 | 16 | 8 |
| space.4 | 24 | 12 |
| space.5 | 32 | 16 |
| radius.box | 12 | 8 |
| radius.container | 18 | 12 |
| radius.connector | 10 | 6 |
| stroke.hairline | 1 | 1 |
| stroke.line | 1.5 | 1.25 |
| font.base | `Inter, Helvetica, Arial, sans-serif` | same |
| font.sm / md / lg | 12 / 14 / 18 | 10.5 / 12 / 15 |
| marker.md | 8 | 6 |
| jump.md | 8 | 6 |

Override purity: `compact` may define only `space`, `radius`, `stroke`, `font`, `marker`, `jump` tokens (and not `font.base`); `vivid` and `night` only `color` tokens.

## Default theme rules (all values are tokens)

| Select | Sets |
|---|---|
| `box` | fill `$color.fill.gray`; stroke `none` (no outline); radius `$radius.box`; padding `$space.3`; font.family/size from `$font.base`/`$font.md`; text.color `$color.ink.gray` |
| `container` | fill `$color.container.fill`; stroke `$color.container.line`; stroke.width `$stroke.hairline`; radius `$radius.container`; padding `$space.4`; gap `$space.4`; text.color `$color.text` |
| `text` | text.color `$color.text`; font as box |
| `connector` | stroke `$color.line`; stroke.width `$stroke.line`; route.radius `$radius.connector`; marker.size `$marker.md`; jump.shape `arc`; jump.size `$jump.md`; text.color `$color.text-muted` |
| `.gray .blue .indigo .violet .green .amber .rose` | fill `$color.fill.<hue>`; text.color `$color.ink.<hue>` |

`containers:` slot layouts are carried over from the retired light theme with spacing tokens (`group` title top-left; `card` header and footer; `panel` title and subtitle; `lane` header left, size 40). A panel title has zero bottom padding. Its subtitle uses `[0, $space.1, $space.3, $space.1]` padding to group the two text blocks and reserve space above the content.

## New and changed entities

- **Style property `route.radius`**: Length ≥ 0; accepts `$radius.*`; not inherited; default 0.
- **`ConnectorGeometry.corners`**: array of `Corner { bend: usize (index of the vertex in the polyline), from: Point, control: Point, to: Point }`; omitted when empty. `bend` counts vertices of the simplified path; hops do not change vertex numbering.
- **`TokenInfo`**: `{ name, kind: "color"|"length"|"number"|"text", value, source?, purpose?, origin }`.
- **Diagnostic `ref.retired_theme`**: error; message names the retired theme; hint names the replacement.
- **Built-in list**: `boxscape/default@1`, `compact@1`, `vivid@1`, `night@1`.
