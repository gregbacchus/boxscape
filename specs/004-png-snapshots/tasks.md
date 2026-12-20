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

## US1 render efficiency
- [X] T008 Reproduce clip and label work failures first, reuse masks and bound updates (INV-S1).
- [X] T009 Test streaming YAML and reduce render-only retained state (INV-M1).
- [X] T010 Compile and share styles across layout and rendering, verify visual parity (INV-D1).
- [X] T011 Index layout and connector work and exercise budget limits (INV-S1).
- [X] T012 Buffer diagnostics and bound off-thread MCP rendering, test parity (INV-I1/I2, INV-C5).
- [X] T013 Review documentation, examples and shipped skills for work accounting, run gates and compare benchmarks (INV-Q4, INV-K).
- [X] T014 Reproduce the missing concurrency bound by inspecting Cargo defaults and journal evidence. Limit test build pressure and verify the full suite under a hard memory cap.

Verification on Linux against 5c812d6, five CLI runs per diagram and ten alternating large and small MCP requests. All 17 fixtures rendered. The 14 previously successful PNG and diagnostic streams were byte-identical. The 5,000-box case fell from 266 to 198 ms CPU and 94 to 73 MiB peak RSS. Warning-heavy output fell from 12,064 writes to 24. Default MCP final RSS fell from 110 to 101 MiB. The single-box 4096-square case took 34 to 38 ms, with a smaller slowdown in 25 alternating pairs pinned to one CPU (25.4 to 26.5 ms).

The rebuilt test profile, full suite (755 passed), five release performance tests, fmt, Clippy, rustdoc and release build ran sequentially under MemoryHigh=2G, MemoryMax=3G, MemorySwapMax=0 and CPUQuota=200%. The scope peaked at 2,150,428,672 bytes including file cache with zero OOM events. Schema and docs drift checks and the 33-page website build passed separately. The hard scope is an optional Linux invocation documented in README. Cargo job and test thread defaults apply directly in the checkout.
