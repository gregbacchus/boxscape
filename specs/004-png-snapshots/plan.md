# Implementation Plan: PNG rendering and image regression tests

Rust 2024. Add a pure render module in boxscape-core using tiny-skia with SIMD disabled, the existing `png` crate directly for encoding, and skrifa for the exact reference glyph outlines (reuse the workspace font reader). Keep fixed-point layout intact, converting to drawing units only at rasterization. Bound raster size and total work. Pass the owned raster to the encoder and convert premultiplied alpha in place. Using the same PNG crate and settings as tiny-skia's borrowed encoder preserves bytes and removes its full-raster copy. Use clap for the file command and rmcp for the inline tool. Share rendering and diagnostics. Use assert_cmd to exercise real files, Insta for binary snapshot review and dify with PNG-only image support for pixel difference images.

Match tiny-skia's channel conversion, including saturated channels above alpha and nonzero channels at zero alpha. If the PNG encoder fails after drawing, report `render.png_encode` alongside the earlier diagnostics.

## Constitution check

INV-D1/D2 use embedded fonts, ordered elements and no core I/O. INV-C2/C5 and INV-I1/I2 share results, with protocol framing at the edges. INV-S1/S4 bound files and drawing. INV-Q4 covers examples, CI and generated reference. Preserve immutable themes with new versions. Feature 004 now covers PNG, gradients remain deferred.

## US1 efficiency

Reuse a single mask across equal sibling clips and restrict connector mask resets to dirty bounds. Compile rule layers once per layout, hand styles to the PNG pass and omit inspection-only anchors. Index plans, attachments, overlaps and spatial candidates with stable traversal and budget checks. Stream physical YAML lines and release parse data before drawing. Buffer CLI JSON diagnostics. Use bounded Tokio blocking execution for MCP and measure allocator retention without changing process-global settings. Preserve INV-D1, INV-D2, INV-S1 and INV-C5. No new dependencies or format changes. Compare fixtures and run gates before committing.

The first shared-pool trial retained 152 MiB across ten large renders (baseline 110 MiB). Use one dedicated worker and a bounded channel to keep allocation reuse local. Cancel queued jobs by dropping the reply receiver. Active jobs retain deterministic core work limits. Enable the existing Tokio sync feature explicitly, already enabled transitively through rmcp.

## Local build memory

The December 20 full test build stopped during concurrent integration-test links. The systemd journal recorded 9.3 GiB peak usage in the affected scope. Set repository defaults of two Cargo jobs and two libtest threads, and use line-table debug info for the test profile. Keep release optimization, debug assertions, overflow checks, and test coverage unchanged. Verify with a separate Linux scope capped at 3 GiB and no swap. No system-wide settings change.
