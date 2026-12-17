# Contract: Room for Connector Labels in Auto-Layout

Implements FR-043. Amends 002 `layout.md` L5 (stack and flow).

## C1. Rule

In a `stack` or `flow` container (including the default flow), the gap between two **consecutive in-flow siblings** `a` then `b` is `max(gap, need)`, where `need` is the largest over the connectors that join them with *facing sides* and have at least one label.

A connector joins them with facing sides when one end addresses `a` and the other `b` (either direction), each as the element itself, with an anchor that is absent (a bare id), `center`, or the side that faces along the flow: `a` its `right` (row) or `bottom` (column), `b` its `left` (row) or `top` (column). Any other anchor, a slot, row or cell target, or a connector between non-consecutive siblings adds nothing.

## C2. Amount

`need = L + M + 2 × s` where `L` is the largest label extent along the flow axis (text width in a row, text height in a column, measured with the connector's effective style and no wrapping), `M` is the sum of the `extent` of the markers at both ends (0 when none), and `s` is the connector's `marker.size` (default 8) used as clearance on each side.

## C3. Properties

- Per pair: only the pairs with such a connector grow; other gaps keep `gap`. Gaps never shrink.
- `need` depends on text and style only, never on positions, so it cannot create a cycle.
- In `flow` the grown gap counts when deciding where a line wraps.
- `grid` is unchanged. Explicit (`at`) children are not in the flow and are not affected.
- `justify: space-between` distributes the free space on top of the grown gaps.
