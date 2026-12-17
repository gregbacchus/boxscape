# Contract: text zones, placement and fit

Covers FR-003, FR-017 to FR-021. Amends 002 `layout.md`. Notation: `g = text.gap`, `P` = box padding, per-axis.

**Rows and columns**: nine positions form 3 rows (T, M, B) by 3 columns (L, C, R). Each zone is measured at its own font (`font.size`, line height) after wrapping at its available width (below); `w`, `h` are measured width and height.

**Placement** (inside the content area, which for cylinders is the body area):

- L left-aligned, C centered, R right-aligned horizontally; T at the top, M vertically centered, B at the bottom.
- A zone's wrap width = row content width − the widths of the other zones in that row − the gaps between them (never below one glyph). The box's `text.align` applies to lines inside a wrapped zone.

**Fit width** (per row, then the maximum, plus `2P`):

| Row content | Need |
|---|---|
| lone C | `wc` |
| C with L and/or R | `wc + 2·(max(wl, wr) + g)` |
| L and R only | `wl + g + wr` |
| lone L or R | `w + g` |

**Fit height** (row heights hT, hM, hB; plus `2P`):

| Rows present | Need |
|---|---|
| lone M | `hM` |
| lone T or B | `h + g` |
| T and B only | `hT + g + hB` |
| M with T and/or B | `2·max(hT, hB) + hM + 2g` |

A text not centered on an axis reserves one extra gap on the opposite side (FR-018), which is what the lone-row rows above encode. Centered texts stay centered (FR-019).

**Overflow**: on fixed axes the existing `layout.text_overflow` warning applies to any zone that does not fit (FR-020).

**Geometry**: `texts.<position>` per zone, `text` is the center zone. Fixtures cover: lone `top-left`; `top-left`+`bottom`; left+center+right; mixed sizes; wrap; each shape.
