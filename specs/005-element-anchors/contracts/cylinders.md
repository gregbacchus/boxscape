# Contract: Cylinders

Implements FR-050 and FR-051. Amends 001 `contracts/anchors.md` (shape catalog) and 002 `contracts/anchors-and-spacing.md` (A1, A2).

## C1. Shapes

| Shape | Caps | Extra anchors |
|---|---|---|
| `cylinder` | top and bottom | `top-center`, `bottom-center` |
| `cylinder-horizontal` | left and right | `left-center`, `right-center` |

Both publish `top right bottom left top-left top-right bottom-left bottom-right center` (the rectangle family on the bounding box). The cap half-size is `ry = round(min(w, h) / 6)`, at most half the cap-axis length.

## C2. Horizontal anchors

For a box `[x0, y0, w, h]`: `left-center = (x0 + ry, cy)` and `right-center = (x1 - ry, cy)`. The horizontal cylinder is the upright cylinder on the transposed box with x and y swapped; its anchors and `side@f` points are derived that way (`top`↔`left`, `right`↔`bottom`, `top-right`↔`bottom-left`, `left-center`↔`top-center`, `right-center`↔`bottom-center`). So `top@f` and `bottom@f` run along the straight edge (clamped to `[x0 + ry, x1 - ry]`), and `left@f` and `right@f` follow the end ellipses.

## C3. Rendering

The body is one closed contour (upper cap arc, straight side, lower cap arc, straight side). The **end face** (the top ellipse of a `cylinder`, the left ellipse of a `cylinder-horizontal`) is drawn over it with white at 40% opacity, or black at 7% when the fill is near white (luminance above 0.97), scaled by the element's `opacity`, then stroked when the element has a stroke. The body must not be drawn with a second contour in the same fill, which cancels under the winding rule.

## C4. Connector ends on a cap center

The visible end face is the top ellipse of a `cylinder` and the left ellipse of a `cylinder-horizontal` (C3). A connector end written on `top-center` or `left-center` lands at the center of that face, so the arrow points into it.

The far cap (`bottom-center`, `right-center`) is not drawn as a face, so its center is inside the plain body. A connector end written on it attaches at `side@0.5` of the side the name gives (`bottom` or `right`), so the line and its marker end on the outline. In `at` and relative values every cap-center anchor is the center of its cap ellipse (C1, C2).

## C5. Text

The text of a cylinder is laid out in the **body**: the box less `2 × cap` on the cap axis, taken from the end-face side (the top for `cylinder`, the left for `cylinder-horizontal`), with padding inside that area. Centering uses that area, so the text center is `cap` lower (or further right) than the box center.

- `fit` on the cap axis: `size = text + 2 × cap`, where `cap = min(size, cross) / 6`. That is `1.5 × text` while that is at most the cross size, otherwise `text + cross / 3`. The text here includes padding.
- A fixed width on a `cylinder-horizontal` wraps at `width − 2 × cap − padding`, where `cap = round(min(width, height) / 6)` when the height is fixed and `round(width / 6)` otherwise.
- `layout.text_overflow` compares the text height with `height − 2 × cap − padding` for a `cylinder`.
