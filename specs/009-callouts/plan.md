# Implementation Plan: Callouts (009)

Spec: [spec.md](spec.md). Contract: [contracts/callouts.md](contracts/callouts.md).

- `model/callout.rs`, reader, canonical writer: a top-level `callouts` map.
- `validate/callouts.rs`: targets and references; reuses the connector attachment checks.
- `geom/layout/callout.rs`: sizing and placement after elements and connectors; geometry gains
  `callouts`; the canvas includes them.
- `render/callouts.rs`: drawn after connectors, before badges.
- Style type `callout`; properties `callout.gap`, `callout.side`, `leader.end`, `leader.color`.
- No new dependencies. Additive within format 0.1.

Markers and the legend (story 3) use the same pass: badges, then callouts, then the legend. Style
types `marker` and `legend`.
