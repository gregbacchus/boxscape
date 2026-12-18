# Gotchas index

Every shipped skill ends with a Gotchas section: each entry names the diagnostic code that reveals the mistake (or says none does), how to avoid it while writing, and shows a broken and a corrected diagram.

| Mistake | Code | Where |
|---|---|---|
| Gap between boxes smaller than the arrowhead or label | `route.marker_clearance` | `draw-diagram`, `draw-flowchart`, `route-diagram-connectors` |
| Two relative sizes that depend on each other | `value.cycle` | `draw-diagram` |
| Misspelled anchor name | `ref.unknown_anchor` | `draw-diagram` |
| Misspelled property | `schema.unknown_property` | `draw-diagram` |
| Percentage inside a container that fits its content | `layout.cycle` | `draw-diagram`, `draw-architecture-diagram`, `route-diagram-connectors` |
| Connector through a box | `route.crosses_element` | `draw-flowchart`, `draw-swimlane-diagram`, `draw-architecture-diagram`, `route-diagram-connectors` |
| Connectors pinned to one point | `route.overlap` | `draw-flowchart`, `draw-swimlane-diagram`, `route-diagram-connectors` |
| Two spellings of one anchor point | `anchor.coincident` | `route-diagram-connectors` |
| Fraction outside 0 to 1 | `anchor.fraction_range` | `route-diagram-connectors` |
| Segment index that does not exist | `route.bad_segment` | `route-diagram-connectors` |
| Word wider than its box, box too short | `layout.text_overflow` | `draw-flowchart`, `fit-diagram-text` |
| Child outside its container | `layout.overflow` | `draw-swimlane-diagram`, `draw-architecture-diagram`, `fit-diagram-text` |
| Badge covering text | `layout.badge_overlap` | `fit-diagram-text` |
| Font that is not measured | `text.font_substituted` | `fit-diagram-text` |
| Misspelled color class | `ref.unknown_class` | `draw-architecture-diagram` |
| Hand-placed boxes drifting off a grid, side branch overlapping its decision, ragged lane columns, labels that are paragraphs | none | `draw-diagram`, `draw-flowchart`, `draw-swimlane-diagram`, `fit-diagram-text` |
