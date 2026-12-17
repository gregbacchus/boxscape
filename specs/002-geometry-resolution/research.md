# Research: Geometry Resolution

Decisions for feature 002. "Verified" means checked in this repository during planning; "Unverified" items become tasks.

## R1. Integer-only numerics (supersedes 001 research R3)

- **Decision**: `Num` (existing: `i64` thousandths of a diagram unit) is the only numeric type that affects geometry. Intermediate products use `i128`. Every operation is checked; overflow yields a `resolve.overflow` diagnostic naming the element and property. Division and percent round half away from zero (A7). Square roots are **exact integer square roots** of a non-negative `i128`, returning the floor, then rounded to nearest by comparing the remainder (rule in `contracts/numerics-and-text.md`). **No `libm`, no `f64`, no trigonometry.**
- **Rationale**: The spec clarification (G-001, G-002) requires platform-identical results. 001's R3 chose `libm` for sine, cosine and square root; the only uses were ellipse angle anchors (`ellipse@deg`, custom SVG, feature 005), curve sampling, and marker rotation. This feature needs none of them: markers rotate by multiples of 90 degrees (coordinate swap), curves are kept as exact cubic control points, and `ellipse@deg` stays with 005 (which may add an integer method then).
- **Facts (verified)**: `Num` exists in `crates/boxscape-core/src/value.rs`. The `libm` crate is not a dependency of `boxscape-core` today.
- **Alternatives**: `libm` (pure Rust but a further dependency and a golden-value CI test to prove cross-platform identity); `f64` with output rounding (drifts).
- **Follow-up**: edit 001's `research.md` R3 and `contracts/anchors.md` (`ellipse@deg` note) to say superseded.

## R2. Diagonal ellipse anchors without trigonometry

- **Decision**: Ellipse compass anchors `ne se sw nw` are defined at the points with `dx = a / sqrt(2)` and `dy = b / sqrt(2)` where `a`, `b` are the half-axes. The constant `1/sqrt(2)` is defined as exactly `0.707107` (isqrt(500000000000) = 707106, remainder rounds up to 707107 per R1; the contract states the constant, with this derivation as a test). Fractional side positions on an ellipse use `y = b * sqrt(1 - (dx/a)^2)` via one exact integer square root.
- **Rationale**: Keeps the existing shape catalogue (anchors.md) while staying integer-only.
- **Alternative**: true 45 degree points on the outline `(a cos 45, b sin 45)` are the same numbers; the difference is only how they are computed.

## R3. Text metrics (spec clarification: Inter plus one monospace family)

- **Decision**: Two reference families: `sans` = Inter, `mono` = one open-licensed monospace family; regular and bold tables each, advance widths in 1/1000 em, committed as generated Rust data (`xtask metrics`), with the OFL notice kept. `serif` and any unknown family map to `sans`. Weight at or above 600 selects bold. Fallback advances unchanged from A1 (CJK, Hangul, full-width and emoji 1000; combining 0; other unlisted 600). No kerning, shaping or hinting.
- **Facts (verified, T017)**:
  - Inter 4.0: `https://github.com/rsms/inter/releases/download/v4.0/Inter-4.0.zip`, zip SHA-256 `ff970a5d4561a04f102a7cb781adbd6ac4e9b6c460914c7a101f15acb7f7d1a4`; licence SIL OFL 1.1 (`LICENSE.txt` in the zip, "Copyright (c) 2016 The Inter Project Authors"). Files used: `extras/ttf/Inter-Regular.ttf` SHA-256 `64f8be6e55c37e32ef03da99714bf3aa58b8f2099bfe4f759a7578e3b8291123`; `extras/ttf/Inter-Bold.ttf` SHA-256 `0cb1bc1335372d9e3a0cf6f5311c7cce87af90d2a777fdeec18be605a2a70bc1`.
  - Monospace family chosen: JetBrains Mono 2.304: `https://github.com/JetBrains/JetBrainsMono/releases/download/v2.304/JetBrainsMono-2.304.zip`, zip SHA-256 `6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf`; licence SIL OFL 1.1 (`OFL.txt` in the zip, "Copyright 2020 The JetBrains Mono Project Authors"). Files used: `fonts/ttf/JetBrainsMono-Regular.ttf` SHA-256 `a0bf60ef0f83c5ed4d7a75d45838548b1f6873372dfac88f71804491898d138f`; `fonts/ttf/JetBrainsMono-Bold.ttf` SHA-256 `5590990c82e097397517f275f430af4546e1c45cff408bde4255dad142479dcb`.
  - Font-reading crate: `ttf-parser` was rejected (RUSTSEC-2026-0192: unmaintained, found by `cargo deny` and `cargo audit`). `skrifa` 0.40 (fontations, MIT OR Apache-2.0) is used instead, in `xtask` only; `cargo deny check` and `cargo audit` pass with it.
  - The version numbers above come from the release tags; the generator also records the name-table version string it reads from each file.
- **Offline drift check**: CI cannot download fonts, so the generator reads font files from a local directory (`--fonts <dir>`, files fetched by hand from the pinned URLs and verified against the recorded SHA-256), and the committed tables' headers record those checksums; the test suite verifies the headers and table shape but does not regenerate. Regeneration is a documented manual step.
- **Font parsing (xtask only)**: a font-reading crate is needed in `xtask` (`skrifa`, see the facts above). It is never a dependency of `boxscape-core`.
- **Still to verify (T020/T021)**: that the generator reads advances from the font files reproducibly (pinned checksums recorded in the generated file's header).
- **Rationale**: Determinism without a shaping dependency; sizes close to real rendering when a renderer embeds the same fonts.
- **Alternatives**: synthetic font (sizes unlike real rendering); generic families only (more tables for little gain).

## R4. Wrapping and line height

- **Decision**: Wrap only when the text has a definite width (G-011a). Line height = `round(font.size × line.height)` with `line.height` token default **1.25** (kept from the draft; matches common UI practice, and every built-in theme can override). A text box has height `lines × line height` and width `max line width`, each rounded once at the end (rounding point P-text).
- **Rationale**: Keeps authored sizes predictable; one rounding point.

## R5. Layout algorithms (finalising A2)

- **Decision**: As A2 with these additions: fill shares use R6 remainder and redistribution rules (spec clarifications); flow wraps when the next child would exceed the content width (strictly greater); grid column count from `columns` (default 1); `space-between` with one child behaves as `start`; `stretch` on the cross axis applies only to children whose cross size is `fill` or unset. Slot reservation as A2 step 6. A cycle is any size or reference dependency on itself and yields `layout.cycle` listing the elements.
- **Rationale**: Each case needs one definite behaviour for exact fixtures.

## R6. `fill` distribution

- **Decision**: Equal shares, floor division, remainder thousandths one each to the first `fill` children in flow order; children violating min or max are frozen and the remainder re-shared, at most one round per `fill` child, with the remainder rule applied every round (spec).
- **Rationale**: Sizes always sum exactly to the available space.

## R7. Even spacing of connector ends on a side (G-033, G-033a, G-033b)

- **Decision**: For each side of each element, collect the connector ends attached to it. Ends with explicit `@f` are fixed at `f`; ends with identical explicit fractions share a point. Let the distinct explicit fractions cut the side into intervals. The `n` unpositioned ends are apportioned to intervals proportionally to interval length by largest remainder (ties to the lower interval); within an interval of length L holding m ends, they sit at `i/(m+1)` of the interval (`i = 1..m`). With no explicit ends this is `i/(n+1)`; a single end sits at the midpoint. Ordering of unpositioned ends along the side: ascending by the projection of the **other end's element box centre** on the side axis (avoids circularity and tends to reduce crossings); ties by connector id, then start before end. A self-loop's two ends order the same way using the element's own centre, so start precedes end. The resolved fraction is rounded at P-spacing.
- **Rationale**: User requirement (evenly spaced unless sharing is stated explicitly); explicit points never move; independent of declaration order (SC-007).
- **Alternatives**: `i/(n+1)` ignoring explicit points (can silently share a point, violating the rule); a flag to share (rejected by the user; equal fractions share).
- **Follow-up**: amend 001 `contracts/anchors.md` (default anchor and bare side names) and the `anchor.coincident` text.

## R8. Default elbow, self-loop, curve

- **Decision**: A3 with the 3-segment limit removed (user decision, spec clarification): the default route always honours both anchor directions, using 1 to 5 segments (rules in `contracts/routes-and-jumps.md` R2); `route.stub` default 16 (theme token); self-loop on the right side by default (spec G-044a) leaving at the first spaced slot of that side and returning at the next, stub outward then a segment parallel to the side then back (U shape); `straight` is one segment; `curve` is one cubic Bézier stored as four exact points `S, S + dS·d, E + dE·d, E` with `d = (|E.x − S.x| + |E.y − S.y|) / 4` rounded (no square root; replaces the draft's `0.5 × |E − S|`). Curves are exact control points; renderers draw them; they are never flattened in resolved geometry.
- **Rationale**: `d` from the Manhattan span keeps curves integer-exact and close in size to the draft's value for typical diagrams; curves do not take part in jumps (spec).
- **Verified (T047)**: the resolved geometry was drawn once with a throwaway SVG and screenshotted (not committed). Curves with spans of about 90, 260 and 600 units (control distance 25, 65 and 160 around the Manhattan span) are smooth and leave and arrive along the anchor directions; the 4-segment perpendicular fallback, the 5-segment opposite-behind route and a perpendicular U all arrive through the attached side as the contract says. `d = round(Manhattan / 4)` is kept.

## R9. Jumps

- **Decision**: A4 with spec clarifications: only orthogonal segments take part; horizontal hops over vertical by default; override and tiebreak as A4 (lexicographically smaller connector id hops on conflict); hops on one segment that overlap or touch merge into one hop spanning first start to last end; hops within `jump.size` of a bend or end marker base, or overlapping a label box, are omitted. Hop size default is the theme token `jump.size` (built-in themes use `$jump.md` = 6); if absent, 6 (the draft's 8 is replaced to match the shipped themes). Candidate crossings are found by sorting segments on the coordinate (sweep by sorted coordinates, ties by connector id), not by hash order.
- **Verified**: built-in themes define `jump.md: 6` and `marker.md: 8` (`theme/builtin/*.theme.yaml`).

## R10. Markers

- **Decision**: Each catalogue marker is one outline in marker units (thousandths of the marker size `s`), made only of polygons, polylines and circles (centre and radius); rotation by 0, 90, 180 or 270 degrees is an exact coordinate transform; scaling is `round(coordinate × s / 1000)` per point. The path is not shortened; each marker publishes a base point (spec). Definitions in `contracts/markers.md`.
- **Rationale**: Matches orthogonal routes and integer-only maths. Curved connectors orient markers along the exit/entry axis (the Bézier's end tangent is axis-aligned by construction).

## R11. Resource limits and budget

- **Decision**: Reuse `limit.work` (deterministic step budget) for resolution; each layout child, each segment pair test and each text glyph step spends budget. No wall-clock use. Hop and spacing passes are `O(n log n)` per connector set via sorting.
- **Rationale**: The core has no clock (INV-D2); 001 already implements the budget.

## R12. Result shape and schema

- **Decision**: `Resolution { geometry?, diagnostics }`: `geometry` is present on success (with `diagnostics` holding warnings) and absent on failure (with `diagnostics` holding all errors); `ResolvedGeometry` serialises with `schema_version: "1"` using `serde`, ordered maps, ids as keys, all lengths as decimal strings or numbers matching `Num` formatting. Schema generated by `schemars` into `schemas/geometry.schema.json`.
- **Rationale**: Same pattern as diagnostics (INV-C1, INV-C3).

## R13. Oracle independence

- **Decision**: The oracle covers only rounding points, cubic control points, spacing arithmetic and marker transforms, is written from `contracts/` without reading `src/geom`, and lives in `tests/support/oracle.rs`. A disagreement is a spec bug and is fixed in the contract first.
- **Rationale**: Spec clarification (hand-derived values plus a small oracle).

## R14. Canvas and defaults

- **Decision**: `canvas.size: auto` = bounds of elements, paths (curves by control points), labels and markers plus `space.canvas`; absent token → 16000 (`CANVAS_MARGIN_DEFAULT`). The built-in themes are immutable per version and do not define `space.canvas`, so the default lives in code, not in the themes.
- **Facts (verified)**: `canvas.size` and the `space.canvas` token are defined in 001's `data-model.md`; the built-in `light.theme.yaml` defines no `space.canvas`; `route.stub` is not a known style property in `theme/style.rs` (a task adds it).
