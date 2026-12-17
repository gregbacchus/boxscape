# Contract: badges

Covers FR-006 to FR-014a, FR-021.

- **Position**: centered on `anchors::anchor(shape, rect, radius, position)`. Rounded corner: the 45° arc point (`r − r/√2` in from each side); radius 0: the corner. Side: its midpoint.
- **Valid positions**: rectangle/rounded eight (no `center`); diamond, ellipse, cylinders `top|right|bottom|left`. Others: `schema.unsupported_position`.
- **Size**: text width (one line, no wrapping) plus the badge's `padding` on each side horizontally and vertically by the badge text height plus padding. Radius `$radius.pill` clamped to half the short side.
- **Look**: `box::badge` rule in the theme (fill, `text.color`, `font.size`, `padding`, `radius`), hue rules `.H::badge`, `.muted::badge`, `.small::badge`. Pill rect origin = point − size/2 (`rdiv`).
- **Independence**: no effect on box size, flow, stack, grid, anchors (SC-002). Included in canvas bounds. A `clip`ping ancestor clips it.
- **Paint order**: all elements, then connectors, then badges (boxes in document order, positions in reading order).
- **Warning** `layout.badge_overlap`: badge rect intersects the box's own text block (any zone). Names the box id and position.
- **Geometry**: `badges.<position> = { box: {x,y,w,h}, text: TextBox }`, omitted when none.

Fixtures (hand-derived, `plain.theme.yaml`): rectangle corner, rounded corner (radius 14), side midpoint, ellipse `top`, odd-size box, wide badge text, badge near canvas edge.
