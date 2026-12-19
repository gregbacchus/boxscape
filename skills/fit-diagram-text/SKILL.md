---
name: fit-diagram-text
description: Make text fit in boxscape diagrams - size boxes to their text, wrap long labels, share leftover width, place several texts in one box, add badges, and avoid overflow and clipped labels. Use when text is clipped, boxes are the wrong size, labels are too long, or a box needs a caption, version or count.
---

# Fit text in diagram boxes

Read `draw-diagram` first. Boxscape measures text itself from committed font tables, so a box either fits its text or says it does not (`layout.text_overflow`). This skill is about choosing sizes so it always does.

## Choose a sizing mode

| You want | Write | Result |
|---|---|---|
| A box exactly as big as its text | `size: [fit, fit]` | width and height follow the text plus padding ([fit-to-text](examples/fit-to-text.boxscape.yaml)) |
| A fixed width, height from the text | `size: [160, fit]` | text wraps at 160 less padding; height grows ([wrapping](examples/wrapping.boxscape.yaml)) |
| A width cap on wrapped text | `max-width: 160` with `size: [fit, fit]` | wraps at the cap |
| The rest of a row | `size: [fill, 56]` in a parent of known width | shares leftover space ([fill-remainder](examples/fill-remainder.boxscape.yaml)) |
| A tidy grid of equal boxes | one shared `size: [w, h]` | choose `w` and `h` for the longest label |

Defaults: a box is 160 wide with a fit height. A single line needs a box about 50 tall (text plus the box padding), so a smaller fixed height gives `layout.text_overflow`; prefer `fit` for height.

## Wrapping rules

- Text wraps only when it has a definite width: a fixed width or `max-width`. With `fit` and no cap a label stays on one line.
- Wrapping breaks at spaces and after `-`. A word wider than the width gets its own line and the warning fires, so for long single words widen the box or use `fit`.
- A diamond's text lives in the middle half of the shape; give a one-word label a diamond about three times the word's width (see `draw-flowchart`).
- Keep labels short (about five words). Put detail in a text zone, not in the label.

## Several texts in one box

For a compact title and caption, use the `top` zone for a bold title and the `bottom` zone for a muted caption. With `fit` height, these two zones need only their heights plus a gap. A `center` title with a `bottom` caption reserves matching space above the title to keep it centered, which makes the card taller. For a wide caption, give the box a width with `size: [width, fit]` using a numeric width. This sets the width used for text wrapping before the container lays out the card. See [title-and-caption](examples/title-and-caption.boxscape.yaml).

`text` can be a map from position (`top-left`, `top`, `top-right`, `left`, `center`, `right`, `bottom-left`, `bottom`, `bottom-right`) to a string or `{text, class, style}` ([text-zones](examples/text-zones.boxscape.yaml)). The classes `muted` and `small` give secondary text. Diamonds and ellipses take only `center`. With `size: [fit, fit]` the box holds every zone plus the gap `text.gap`; a lone corner text reserves a gap on the opposite sides, so the box is a little bigger than the text ([lone-corner-gap](examples/lone-corner-gap.boxscape.yaml)).

## Badges

`badge: "3"` puts a pill on the top-right of a rectangle; a map places several (`top-right`, `bottom-left`, and so on); `class` colors one ([status-badges](examples/status-badges.boxscape.yaml)). A badge never changes size or layout and is centered on the outline, so it needs clear space at its corner. Rectangles and rounded boxes accept the eight outline positions; ellipses, diamonds and cylinders accept `top`, `right`, `bottom`, `left` (the default `top-right` is rejected there, so name a position).

## Examples

| Need | Example |
|---|---|
| Size to the text | [fit-to-text](examples/fit-to-text.boxscape.yaml) |
| Wrap long labels | [wrapping](examples/wrapping.boxscape.yaml) |
| Share the rest of a row | [fill-remainder](examples/fill-remainder.boxscape.yaml) |
| Compact title and caption with a deliberate width | [title-and-caption](examples/title-and-caption.boxscape.yaml) |
| Title, caption and version in one box | [text-zones](examples/text-zones.boxscape.yaml) |
| Why a corner-only box is roomy | [lone-corner-gap](examples/lone-corner-gap.boxscape.yaml) |
| Counts and status pills | [status-badges](examples/status-badges.boxscape.yaml) |
| A quiet caption under a box | [caption-text](examples/caption-text.boxscape.yaml) |

Search more with `boxscape skills examples "badge"`.

## Gotchas

### A word wider than its box

**Cite:** `layout.text_overflow`. **Avoid:** a fixed width must be at least as wide as the longest word plus padding; for text you do not control use `size: [fit, fit]` or a wider box. The same warning appears for a fixed height under about 50 with one line of text. **Fix:** widen the box or use `fit`.

```yaml expect=layout.text_overflow
boxscape: "0.1"
title: Word wider than its box

elements:
  a:
    type: box
    text: Internationalization
    size: [100, fit]
```

```yaml
boxscape: "0.1"
title: Box that fits its word

elements:
  a:
    type: box
    text: Internationalization
    size: [fit, fit]
```

### A badge on a box too flat for its text

**Cite:** `layout.badge_overlap`. **Avoid:** a badge is centered on the outline, so on a box shorter than its text plus padding it covers the text; give boxes normal height (`fit`) and prefer the corner positions. **Fix:** use `fit` or move the badge. The demo also raises `layout.text_overflow` because the box is too short for its text.

```yaml expect=layout.badge_overlap,layout.text_overflow
boxscape: "0.1"
title: Flat box with a top badge

elements:
  tag:
    type: box
    text: abcdefghij
    badge:
      top: x
    size: [160, 20]
```

```yaml
boxscape: "0.1"
title: Box with room for its badge

elements:
  tag:
    type: box
    text: abcdefghij
    badge: x
    size: [fit, fit]
```

### Wrapped text that outgrows a fixed container

**Cite:** `layout.overflow`. **Avoid:** a `fit` height grows with the text, so the container around it must not have a fixed height; leave containers at `fit` too. **Fix:** remove the container's `size` (the warning prints how big its content box is).

```yaml expect=layout.overflow
boxscape: "0.1"
title: Wrapped text taller than its container

elements:
  card:
    type: container
    size: [220, 90]
    children:
      note:
        type: box
        text: This note wraps onto several lines and grows taller than the card
        size: [160, fit]
```

```yaml
boxscape: "0.1"
title: Container that fits its text

elements:
  card:
    type: container
    children:
      note:
        type: box
        text: This note wraps onto several lines and the card grows with it
        size: [160, fit]
```

### A font family that is not measured

**Cite:** `text.font_substituted`. **Avoid:** only `sans` (Inter) and `mono` (JetBrains Mono) are measured, with the aliases `sans-serif`, `system-ui`, `Inter`, `monospace`. Any other family, including `serif`, is measured as sans, so the box may be the wrong size for the font a viewer draws. Prefer the theme's fonts. **Fix:** use `sans` or `mono`.

```yaml expect=text.font_substituted
boxscape: "0.1"
title: Font family that is not measured

elements:
  a:
    type: box
    text: Hello
    style:
      font.family: serif
```

```yaml
boxscape: "0.1"
title: Font family that is measured

elements:
  a:
    type: box
    text: Hello
    style:
      font.family: mono
```

### A label that is really a paragraph

**Cite:** No diagnostic. **Avoid:** text that fits can still be too long to read in a box; nothing warns about a ten-line label. Keep a label to about five words and move detail into a caption zone (`bottom` with `muted` and `small`), a neighboring `type: text` element, or the prose around the diagram. See [text-zones](examples/text-zones.boxscape.yaml) for the caption pattern.

```yaml
boxscape: "0.1"
title: Label with a caption

elements:
  service:
    type: box
    text:
      center: Order service
      bottom:
        text: validates and prices orders
        class:
          - muted
          - small
    size: [fit, fit]
```
