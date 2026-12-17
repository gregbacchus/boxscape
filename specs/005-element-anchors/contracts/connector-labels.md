# Contract: Connector label gaps

Implements FR-055.

## L1. Property

| Property | Value | Default |
|---|---|---|
| `label.padding` | a length of at least 0 | `$space.1` (theme `connector` rule) |

A connector style property, set in a theme rule, in `styles`, or in a connector's own `style`. It does not inherit.

## L2. The gap

The connector line is stroked with a cut-out: no pixel of the line inside any of its labels' boxes, each grown by `label.padding` on every side, is drawn. With a padding of 0 the cut is exactly the label box. Dashes, hops and corners are unaffected outside the cut.

## L3. What is not touched

Nothing is painted behind a label, so the surface under it (canvas, container tint, a box) shows through unchanged. Markers are not cut. Other connectors' lines that cross a label are not cut. Geometry is unchanged: `labels[].box` is still the text box.
