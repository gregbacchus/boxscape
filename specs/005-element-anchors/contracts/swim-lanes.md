# Contract: Swim lanes

Implements FR-056 to FR-059.

## S1. Vertical slot text

A slot layout in a theme (`containers:`) with `direction: column` shows the slot's text vertically: the block is turned a quarter turn counterclockwise, so lines read bottom to top and the tops of the letters point left. `direction: row` (the default) is the unturned text. Wrapping is not applied to turned text; a line break in the text still breaks the line.

Sizes: for a turned block of text size `(tw, th)` (the width of its widest line and its height), the slot node's own width is `th` and its height is `tw`. A `left` or `right` band is `size` thick when set, otherwise `th` plus the slot padding.

Placement: the node is placed in its band as for any slot (`align` along the band, centered across it). The published text box has `rotate: 270`; its `at` is the top-left of the rectangle the turned block covers (`th` wide, `tw` high), its `width` and `height` stay `tw` and `th`, and each line's `x`, `y` are offsets inside the unturned block. A drawing maps text-space `(u, v)` to `(at.x + v, at.y + tw - u)`.

## S2. The built-in lane

`lane.header` is `placement: left`, `size: 40`, `direction: column`, `align: center`: a 40-wide band down the lane's left edge, its title centered along it.

## S3. Crossing a container

`route.crosses_element` considers every named element that is not a container, except the two endpoints and their ancestors (this narrows 002 routes-and-jumps L-crosses). Children of a crossed container are still elements.

## S4. Overflow message

`layout.overflow`: `'<id>' extends outside the content box of '<parent>': it spans x <x0> to <x1> and y <y0> to <y1>, but the content box is <w> by <h>.` Coordinates are the child's box in the parent's content space (diagram units).

## S5. Bands sit at the edge

Implements FR-060. Amends 002 `layout.md` L7. A slot band is placed from the container's border edge, not from the content box: the first band on an edge touches it, later bands stack inward, and a band's own `padding` is its only inset. With `reserve(edge)` the thickness the bands take on an edge and `pad(edge)` the container's padding, the content box starts at `max(pad, reserve)` from an edge with slots and at `pad` from any other edge. A `fit` container's size is the larger of (its children's extent plus its content insets) and (the widest or tallest band content plus that band's padding). When `pad = 0` the numbers are those of 002.
