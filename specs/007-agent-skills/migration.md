# Migration record: developer skill to shipped skills (T052)

The old developer skill `.agents/skills/boxscape-format/SKILL.md` (text in git history before commit `8053c92`) had 15 numbered rules (0 to 14). Each now lives in a shipped skill; the developer skill is a pointer plus the contributor-only "when you change the format" checklist.

| Old rule | Topic | Now in |
|---|---|---|
| 0 | Themes, hue classes, tokens, retired themes, `route.radius` | `draw-diagram/SKILL.md` "Themes and styling"; `route-diagram-connectors/SKILL.md` (rounded bends); generated tables in `draw-diagram/references/format-primer.md` |
| 1 | First line, top-level keys | `draw-diagram/SKILL.md` "Format primer" |
| 2 | Block style, 2-space indent, flow only for 2 to 4 scalars | `draw-diagram/SKILL.md` "Format primer"; `references/workflow.md` "Canonical form" |
| 3 | Quote strings YAML might retype | `draw-diagram/SKILL.md` "Format primer" |
| 4 | Element ids | `draw-diagram/SKILL.md` "Format primer"; pattern in `references/format-primer.md` |
| 5 | Element types and shapes | `draw-diagram/SKILL.md` "Format primer"; `references/format-primer.md` (generated) |
| 6 | `at`, `size`, value forms | `draw-diagram/SKILL.md`; `references/layout.md` |
| 7 | Connectors, routing, ends, jumps | `route-diagram-connectors/SKILL.md` |
| 8 | Even spacing of ends, shared fractions | `route-diagram-connectors/SKILL.md` (gotchas `route.overlap`, `anchor.coincident`); `draw-flowchart/SKILL.md` (two exits on one side) |
| 9 | Segments, `via`, `stub`, pins | `route-diagram-connectors/SKILL.md` (pin-segment, waypoint-detour examples; `route.bad_segment`) |
| 10 | Geometry resolution is all or nothing | `draw-diagram/SKILL.md` "Format primer"; `references/workflow.md` |
| 11 | Content box, `"50%"` centering, swim lanes | `draw-diagram/references/layout.md`; `draw-swimlane-diagram/SKILL.md` |
| 12 | Styling in themes, classes, `styles:` | `draw-diagram/SKILL.md` "Themes and styling" |
| 13 | Badges | `fit-diagram-text/SKILL.md` (status-badges example; `layout.badge_overlap`) |
| 14 | Text zones, `size: fit`, `text.gap`, lone corner | `fit-diagram-text/SKILL.md` (text-zones, lone-corner-gap examples) |
| Validate section | Placement, anchors, diagnostics, fixes | `draw-diagram/references/workflow.md`; `references/layout.md`; gotchas across skills |
| Canonicalize | One canonical text; bless | `references/workflow.md` "Canonical form"; the bless command stays contributor-only in `.agents/skills/boxscape-format` |
| When you change the format | Contributor checklist | stays in `.agents/skills/boxscape-format/SKILL.md` |
