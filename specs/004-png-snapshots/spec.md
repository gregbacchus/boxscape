# Feature Specification: PNG rendering and image regression tests

## User Scenarios & Testing

### US1 (P1) Export a diagram
An agent renders a file or inline diagram with Boxscape. Valid input produces a standalone PNG with the resolved shapes, text and connections. Invalid or oversized input gives actionable errors without writing an image (INV-C2, INV-S1). Both frontends produce identical bytes (INV-C5).

### US2 (P1) Review a visual regression
Every valid diagram example has its own default-theme image produced by the real file command. When pixels change, reviewers can see the previous, new and highlighted difference images, then accept or reject the individual change. No browser, system fonts or intermediate vector files.

### US3 (P1) Match the supplied services mockup
Show Web, API and Auth inside Services, connected to Database, Cache and Queue. The default uses the six pastel hues, legible proportional text, box and container radii 14 and 20, padding and gap 28 for containers, 1-unit pale outlines, slate connectors of width 1.6 with radius 10. Compact uses 14 spacing and 12.5 type. A theme change preserves explicit author styling.

## Requirements

- FR-001 Render the same PNG on repeated runs, honoring theme values, shape and route geometry, markers, jumps, labels and clipping (INV-D1, INV-D2).
- FR-002 Bound input, dimensions and drawing work. Confine relative files to the input directory (INV-S1, INV-S4).
- FR-003 Compare PNG pixels with a maintained snapshot library and retain visible differences even on CI. Replace the SVG previews (INV-Q4).
- FR-004 Apply the screenshot measurements to new pinned theme versions. Keep old pins available and prevent font substitution in the new default.

## Success Criteria

All example commands produce a PNG. Changing a fill fails the relevant snapshot and shows the affected region. Restoring it passes. The website pairs each diagram with its image. The services example can be compared with the supplied reference.

## Assumptions

Default snapshots replace the theme list, keeping inline styles and tokens. Authored variants also get coverage to preserve theme-specific documentation and geometry examples. The gradient illustration is a separate future override. The screenshot uses a scaled presentation of the diagram.

> **Amended by [005-element-anchors](../005-element-anchors/spec.md).** The `@2` built-in theme versions introduced here were collapsed back to `@1` while the format is in development.

## US1 refinement • render efficiency

FR-005 Preserve successful PNG bytes, structured diagnostics and geometry while reducing repeated work and temporary storage (INV-D1, INV-C5). A 4096-square canvas with three short labeled connections and a 1000-square canvas with 50 clipped children or 50 labeled connections must render within the existing work limit (INV-S1). Repeated requests must keep the server responsive with bounded active renders. Compare release CPU, peak and retained memory, and output calls against 0.3.3.
