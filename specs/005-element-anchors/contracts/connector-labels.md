# Contract: Connector label backgrounds

Implements FR-055.

## L1. Properties

| Property | Value | Default |
|---|---|---|
| `label.fill` | a color, `none` or `transparent` | unset: the surface behind the label (L2) |
| `label.padding` | a length of at least 0 | `$space.1` (theme `connector` rule) |

Both are connector style properties, set in a theme rule, in `styles`, or in a connector's own `style`. Neither inherits.

## L2. The surface behind a label

Elements are painted outermost first. For each container with a visible fill, its rectangle and fill are recorded; a translucent fill is composited over the surface already behind it, so the recorded color is opaque. A label sits on the **last** recorded container whose rectangle contains the center of the label box, or on the canvas when none does.

## L3. Drawing

The background rectangle is the label box grown by `label.padding` on every side, filled with `label.fill` when set (`none` and `transparent` draw nothing) and with the surface otherwise. It is painted over the connector line and under the label text. Geometry is unchanged: `labels[].box` is still the text box.
