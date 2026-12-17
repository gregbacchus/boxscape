# Contract: part values (`text` and `badge`)

Covers FR-001, 002, 004, 005, 006, 009, 025.

1. `text` and `badge` accept a string, or a map from position to a *part value*. A part value is a string or `{text, class, style}`.
2. `text: S` means `{center: S}`. `badge: S` means `{top-right: S}`.
3. Keys are the nine position names. Others (including `start`/`end`) give `schema.bad_enum` listing the nine names, hinting that `start`/`end` belong to connector `anchor`.
4. Empty map, empty string, or empty `text` in a mapping: `schema.bad_value`.
5. Canonical form: a map holding only a plain `center` text (or only a plain `top-right` badge) is written as the string; otherwise entries are in reading order, each as a string when it has no `class` or `style`, else a mapping with keys `text`, `class`, `style`.
6. `parse → canonicalize → parse` is lossless; `{center: X}`, `{center: {text: X}}` and `X` canonicalize identically.
7. `style` allow-lists: zone: `font.family`, `font.size`, `font.weight`, `line.height`, `text.color`, `opacity`. Badge: those plus `fill`, `stroke`, `stroke.width`, `radius`, `padding`. Anything else: `schema.unsupported_property`, listing the allowed set.

Examples (executed): `examples/text/zones.boxscape.yaml`, `examples/text/badge.boxscape.yaml`, `examples/errors/*` for each code.
