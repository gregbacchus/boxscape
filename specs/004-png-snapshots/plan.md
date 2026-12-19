# Implementation Plan: PNG rendering and image regression tests

Rust 2024. Add a pure render module in boxscape-core using tiny-skia with SIMD disabled, the existing `png` crate directly for encoding, and skrifa for the exact reference glyph outlines (reuse the workspace font reader). Keep fixed-point layout intact, converting to drawing units only at rasterization. Bound raster size and total work. Pass the owned raster to the encoder and convert premultiplied alpha in place. Using the same PNG crate and settings as tiny-skia's borrowed encoder preserves bytes and removes its full-raster copy. Use clap for the file command and rmcp for the inline tool. Share rendering and diagnostics. Use assert_cmd to exercise real files, Insta for binary snapshot review and dify with PNG-only image support for pixel difference images.

Match tiny-skia's channel conversion, including saturated channels above alpha and nonzero channels at zero alpha. If the PNG encoder fails after drawing, report `render.png_encode` alongside the earlier diagnostics.

## Constitution check

INV-D1/D2 use embedded fonts, ordered elements and no core I/O. INV-C2/C5 and INV-I1/I2 share results, with protocol framing at the edges. INV-S1/S4 bound files and drawing. INV-Q4 covers examples, CI and generated reference. Preserve immutable themes with new versions. Feature 004 now covers PNG, gradients remain deferred.
