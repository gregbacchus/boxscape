# Data Model: Modern Built-in Themes

Contrast ratios below were computed (WCAG relative luminance) while planning; the contrast test is the authority.

## Token tables

Hues: `grey, blue, indigo, violet, green, amber, rose`. Each hue has `colour.fill.<hue>` and `colour.ink.<hue>` (text on that fill).

| Token | default | vivid | night |
|---|---|---|---|
| colour.canvas | #ffffff | #ffffff | #0f172a |
| colour.text | #1f2937 | #1f2937 | #e5e7eb |
| colour.text-muted | #64748b | #475569 | #94a3b8 |
| colour.line | #94a3b8 | #475569 | #64748b |
| colour.container.fill | #f8fafc | #f1f5f9 | #1e293b |
| colour.container.line | #e2e8f0 | #cbd5e1 | #334155 |
| fill.grey / ink.grey | #f1f5f9 / #1f2937 (13.4) | #64748b / #ffffff (4.8) | #334155 / #f1f5f9 (9.5) |
| fill.blue / ink.blue | #dbeafe / #1e3a8a (8.5) | #2563eb / #ffffff (5.2) | #1e3a5f / #dbeafe (9.4) |
| fill.indigo / ink.indigo | #e0e7ff / #312e81 (9.3) | #4f46e5 / #ffffff (6.3) | #2e2f6b / #e0e7ff (9.8) |
| fill.violet / ink.violet | #ede9fe / #4c1d95 (9.2) | #7c3aed / #ffffff (5.7) | #3f2d6b / #ede9fe (9.8) |
| fill.green / ink.green | #d1fae5 / #065f46 (6.8) | #047857 / #ffffff (5.5) | #14463a / #d1fae5 (9.4) |
| fill.amber / ink.amber | #fef3c7 / #78350f (8.1) | #fbbf24 / #1f2937 (8.8) | #5a4410 / #fef3c7 (8.3) |
| fill.rose / ink.rose | #ffe4e6 / #881337 (8.0) | #e11d48 / #ffffff (4.7) | #5c1f2e / #ffe4e6 (10.3) |

(Prefixes `colour.` omitted on the fill and ink rows.)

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

Override purity: `compact` may define only `space`, `radius`, `stroke`, `font`, `marker`, `jump` tokens (and not `font.base`); `vivid` and `night` only `colour` tokens.

## Default theme rules (all values are tokens)

| Select | Sets |
|---|---|
| `box` | fill `$colour.fill.grey`; stroke `none`; stroke.width 0 as `$stroke.hairline` unused; radius `$radius.box`; padding `$space.3`; font.family/size from `$font.base`/`$font.md`; text.colour `$colour.ink.grey` |
| `container` | fill `$colour.container.fill`; stroke `$colour.container.line`; stroke.width `$stroke.hairline`; radius `$radius.container`; padding `$space.4`; gap `$space.4`; text.colour `$colour.text` |
| `text` | text.colour `$colour.text`; font as box |
| `connector` | stroke `$colour.line`; stroke.width `$stroke.line`; route.radius `$radius.connector`; marker.size `$marker.md`; jump.shape `arc`; jump.size `$jump.md`; text.colour `$colour.text-muted` |
| `.grey .blue .indigo .violet .green .amber .rose` | fill `$colour.fill.<hue>`; text.colour `$colour.ink.<hue>` |

`containers:` slot layouts are carried over from the retired light theme with spacing tokens (`group` title top-left; `card` header and footer; `panel` title and subtitle; `lane` header left, size 40). Container-slot padding uses `$space.3`.

## New and changed entities

- **Style property `route.radius`**: Length ≥ 0; accepts `$radius.*`; not inherited; default 0.
- **`ConnectorGeometry.corners`**: array of `Corner { bend: usize (index of the vertex in the polyline), from: Point, control: Point, to: Point }`; omitted when empty. `bend` counts vertices of the simplified path; hops do not change vertex numbering.
- **`TokenInfo`**: `{ name, kind: "colour"|"length"|"number"|"text", value, source?, purpose?, origin }`.
- **Diagnostic `ref.retired_theme`**: error; message names the retired theme; hint names the replacement.
- **Built-in list**: `boxscape/default@1`, `compact@1`, `vivid@1`, `night@1`.
