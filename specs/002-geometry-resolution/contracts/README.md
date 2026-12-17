# Contracts: Geometry Resolution

Normative prose for feature 002. Together these replace 001's `contracts/algorithms.md` A1 to A4 and A7 and amend `contracts/anchors.md`. A5 (mind map) and A6 (callout placement) stay in 001's contracts and are finalized by features 005 and 004.

| File | Covers | Requirements |
|---|---|---|
| [numerics-and-text.md](numerics-and-text.md) | Fixed-point rules, rounding points, integer square root, text measurement | G-001 to G-014 |
| [layout.md](layout.md) | Sizing, stack, flow, grid, slots, fill, overflow, cycles | G-020 to G-026 |
| [anchors-and-spacing.md](anchors-and-spacing.md) | Shape anchors, `side@f`, even spacing of connector ends | G-030 to G-033b |
| [routes-and-jumps.md](routes-and-jumps.md) | Default elbow, waypoints, self-loops, straight, curve, jumps, label boxes | G-040 to G-052 |
| [markers.md](markers.md) | Marker outlines, base points, orientation | G-060, G-061 |
| [resolved-geometry.md](resolved-geometry.md) | Result structure, ordering, schema | G-070 to G-074 |
| [diagnostics.md](diagnostics.md) | New and changed diagnostic codes | G-073 |

Resolution order: style cascade, text measurement, bottom-up sizes, top-down positions, anchors and spacing, connector routes, jumps, label boxes, marker outlines. Constants are listed as `constant = value (source)`; there are no provisional values in these contracts.
