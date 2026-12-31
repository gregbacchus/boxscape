# Contract: callouts, markers and legend (feature 009)

## Format

```yaml
callouts:
  <id>:                 # shares the id namespace of elements and connectors
    text: string        # required
    target: ref | [x, y]
    at: [x, y]          # center of the box, diagram space; numbers or relative references
    class: [..]
    description: string
    style: { .. }
```

At least one of `target`, `at` and `marker` is required. A callout without a target is a note.

`target` is an element, anchor, slot, row or cell attachment; a connector id, optionally
`id@fraction`; or a point.

## Size

Width is the natural text width plus padding, at most `max-width` (token `size.callout.max-width`,
200); text wraps to it, and the box fits the longest line. Callouts naming the same `width.share`
group (default `none`) take the widest width in the group.

## Appearance

Default: a light `color.fill.gray` fill, no outline, corners rounded by `radius` (6) except the
two the bar touches, and an accent bar `callout.bar` thick (3, `0`
for none) in `callout.bar.color`. The bar is on the side the lead-line leaves from (left for a
note); unless `text.align` is set, text aligns to it (centered for a top or bottom bar). Hue classes
color the fill and bar.

## Placement

Callouts with `at` are placed first, then the rest, each set in id order. A callout with `at` that
covers something raises `layout.callout_overlap`.

Obstacles: leaf element boxes, container borders, slot text, badges, connector segments (a curve
counts as its chord), connector labels, and earlier callouts and their lead-lines.

Without `at`:

1. Preferred side: the target anchor's side (`top`, `right`, `bottom`, `left`), else `callout.side`
   (default `right`). The rest follow in the order right, left, top, bottom.
2. Distance from the target: `callout.gap` (32 by default) plus k x 16, k from 0 to 39.
3. At each distance each side is tried with slides 0, -24, 24, -48, 48, -96, 96 along it. With an
   anchor side, that side is searched at every distance before any other.
4. A candidate is taken when it overlaps no obstacle and its lead-line passes through no leaf
   element, slot text, connector label (other than one of the targeted connector) or earlier callout.
5. If none qualifies: the preferred side at the gap, with `layout.callout_no_space`.

## Lead-line

Drawn above elements and below connectors and their labels; its end marker and the callout box are
drawn above connectors.

A straight line from the middle of the facing side of the callout box to the target: the named
point, or the middle of the target's facing side. A connector without `@fraction` is targeted at the
first of 0.5, 0.25, 0.75, 0.15, 0.85, 0.1, 0.9 that no label covers. Marker `leader.end`
(default `dot`, size `marker.leader`, 5), color `leader.color`, else
the bar color (`color.leader` by default, quieter than connectors), a hairline, `leader.style` `dashed` by default.

## Markers and legend

```yaml
callouts:
  <id>: { marker: "1", ... }      # block style in real documents
markers:
  <id>: { label: "1", target: ref | [x, y], class, style, description }
legend: { title: string, at: [x, y], class, style }
```

- A label is 1 to 4 characters. A callout with `marker` needs no `target` or `at` when there is a
  legend.
- With a legend, numbered callouts are listed and not drawn (`at` is ignored); each with a `target`
  gets a badge there. Without one, the callout is drawn with its text prefixed `N. ` and its badge
  replaces the lead-line's end marker.
- `markers:` adds badges for a label. Badge ids in the geometry are the marker id, or the callout id.
- A badge is 18 high, centered on: the named anchor or point; else the element's top right corner,
  a row's or cell's right middle, or the place on a connector.
- Legend rows are ordered by numeric label, then text. Without `at` the legend goes 32 below
  everything, at the left edge. A legend with no numbered notes is not drawn.
- `marker.duplicate`: two callouts carry one label. `marker.unmatched`: a marker with no note, or a
  note with neither a target nor a marker. Both are warnings.

## Published geometry

- `callouts.<id>`: `box`, `text`, `bar` (absent when `callout.bar` is 0) and `leader`
  (`from`, `to`, `marker`; absent for a note).
- `markers.<id>`: `box`, `label`; keyed by marker id, or by callout id.
- `legend`: `box`, `title`, `entries` (`marker`, `text`).

All in diagram space. The canvas includes them.
