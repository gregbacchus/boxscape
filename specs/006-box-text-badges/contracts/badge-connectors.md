# Contract: connectors and badges

Covers FR-015, FR-016, FR-016a. Amends 002 `routes-and-jumps.md`.

- A connector end whose attachment point lies inside a badge rectangle of the same element moves along its approach direction to the first point on the pill outline. The marker sits there.
- Published `Attachment` (anchor name, fraction), the spacing of several ends along a side, and the element's `anchors` are unchanged.
- Badge rectangles are obstacles belonging to their element: a route crossing one, with neither end on that element or an ancestor, raises `route.crosses_element` naming element and badge position. Own-element ends and ancestors are exempt.
- Determinism: end shift is integer arithmetic on the rounded pill outline; with a pill radius it uses the arc, otherwise the straight edge.

Fixtures: side attachment to `top-right` on a rectangle; fixed `anchor: top-right`; two connectors spread on a side with one landing in the badge; route crossing a foreign badge.
