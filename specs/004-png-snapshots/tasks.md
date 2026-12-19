# PNG tasks
## US1
- [X] T001 Test CLI output, invalid and oversized input in crates/boxscape-cli/tests/render.rs (INV-I1/S1).
- [X] T002 Implement bounded drawing in crates/boxscape-core/src/render.rs and CLI and MCP adapters in their src directories (INV-C5).
## US2
- [X] T003 Exercise PNG files and visible changes in crates/boxscape-cli/tests/visual.rs with reviewed baselines and CI artifacts (INV-D1).
## US3
- [X] T004 Test then implement new versioned default and compact styling in crates/boxscape-core/src/theme/builtin and examples/themes.
## Verification
- [X] T005 Replace SVG previews, update README.md, examples/README.md and generated website reference and run gates (INV-Q4).
- [X] T006 Reuse the owned raster during PNG encoding. Check the 4096 × 4096 CLI peak memory and preserve PNG bytes, including transparent pixels (INV-S1, INV-D1, INV-C5).
