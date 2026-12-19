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
  Three Linux release CLI runs at 4096 × 4096 on a fixed canvas with one labeled box, using `/usr/bin/time -f '%M' boxscape render INPUT -o OUTPUT`. Peak RSS in KiB was 137,232 / 137,576 / 137,604 before the owned encoder (`6868361^`) and 71,956 / 71,976 / 71,768 with the owned encoder and compatibility fix. Median peak RSS fell by about 64 MiB. `cmp` verified identical PNG files.
- [X] T007 Verify legacy PNG bytes for out-of-range channels and preserve earlier diagnostics when encoding fails. Document `render.png_encode` in the README, diagnostic reference, and shipped drawing skill, with a tested JSON report (INV-D1, INV-C5, INV-Q4, INV-Q5, INV-K).
