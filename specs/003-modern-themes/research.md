# Research: Modern Built-in Themes

## R1. Name of the connector radius property

**Decision**: `route.radius` (a non-negative length; default 0; token form `$radius.*`). Sits beside `route.stub`. Applies to connectors only; ignored for curve routes.
**Rationale**: the `route.*` family already holds route shape settings; `radius` alone already means box corners.
**Alternatives**: `corner.radius` (new namespace for one property), `connector.radius` (breaks the dotted-by-topic pattern).

## R2. Overrides are token-only themes; the default's rules read only tokens

**Decision**: `default` defines tokens and rules whose every value is a `$token` (padding, gap, radii, font sizes, colours, strokes). `compact`, `vivid` and `night` contain only `tokens:`, no rules and no containers. A test enforces which token namespaces each override may touch (compact: `space`, `radius`, `font`, `marker`, `jump`, `stroke`; vivid and night: `colour`).
**Rationale**: stacking is then trivially order-independent across aspects, and an override cannot accidentally restyle something it should not (FR-005). It also lets agents reason about a stack as one token table.
**Alternatives**: overrides carrying rules (hard to prove aspect-purity, order-sensitive); a `variant:` mechanism (new machinery, rejected by Principle VII).
**Consequence**: `night` is a name, not `dark`, so the retired `dark@1` text is never reused with different content (FR-020a keeps its meaning).

## R3. The default theme is the implicit first layer

**Decision**: theme resolution always includes `boxscape/default@1` first, before the diagram's own `theme` list (a no-op when already first). Naming it again later changes nothing because includes are de-duplicated by reference; documented.
**Rationale**: the clarified rule "engine defaults equal the default theme, for every stack, no opt-out" is exactly that, with no extra fallback tables in code.
**Effect on 002 fixtures**: any fixture without a theme would gain default padding, gap and fonts. They instead `extends` a new `examples/geometry/plain.theme.yaml` that sets every geometry-relevant property to the old bare value (zero padding, gap and margin, no stroke, the old font and size). Expected JSON is then unchanged and SC-003 is checked by running the existing fixtures untouched. Anything that still shifts is re-derived by hand and listed in the migration note.
**Alternatives**: keep a hidden bare baseline (rejected by the owner: "we want it to look nice").

## R4. Rounded-bend geometry

**Decision**: for every bend between two axis-aligned segments, distance `d = min(r, ⌊len_in/2⌋, ⌊len_out/2⌋, free_in, free_out)` where `free_*` is the distance from the bend to the nearest hop edge on that segment (or the segment end). Trim points lie at distance `d` along each segment from the bend; the control point is the bend itself; the curve is the quadratic Bézier trim₁ → bend → trim₂. All values are exact integers in thousandths (halving floors; named rounding point). Bends where either segment is not axis-aligned stay sharp (waypoints routes with diagonals, if any). `d = 0` produces no corner entry. Curve routes ignore the property.
**Published**: `ConnectorGeometry.corners: [{bend, from, control, to}]`, omitted when empty, so radius 0 output is byte-identical (SC-003). `path` remains the exact polyline; renderers draw `path` with each corner replaced by its curve.
**Marker rule**: markers use the final straight segment as today. If `d` of the last bend would leave less than the marker's clearance on the final segment, the clamp includes `len_out - marker clearance`, so the arrow never sits on a curve (FR-011).
**Rationale**: integer-only, no square roots; a quadratic Bézier with the corner as control point is visually a rounded corner and exactly representable. Authors only ever set a radius.
**Alternatives**: circular arc (needs sqrt and rational control points); cubic approximation (constant 0.5523 not exact).

## R5. Token listing

**Decision**: `boxscape_core::theme::token_listing(&Loaded) -> Vec<TokenInfo>`, sorted by name: `name`, `kind` (colour, length, number or text, from namespace), `value` (resolved through references), `source` (`$other` if the author wrote a reference), `purpose` (from a static catalogue; `null` for author-defined tokens), `origin` (theme reference or `diagram`). A coverage test fails if a built-in defines a token with no catalogue entry (INV-Q5).
**Rationale**: no new field in the theme format; purposes are versioned with the built-ins they describe, and generated into docs from the same table.
**Alternatives**: a `describe:` map inside theme files (format change, schema churn, a second place to forget).

## R6. Palette and class hooks

**Decision**: palette tokens are `colour.fill.<hue>` and paired `colour.ink.<hue>` for hues `grey, blue, indigo, violet, green, amber, rose`. The default theme also ships class rules `.blue`, `.indigo`, `.violet`, `.green`, `.amber`, `.rose`, `.grey` that set `fill` and `text.colour` from those tokens, so an author writes `class: [blue]` and a stack change recolours it. Unstyled boxes use `grey` (clarified: no cycling).
**Other tokens**: `colour.canvas`, `colour.text`, `colour.text-muted`, `colour.line`, `colour.container.fill`, `colour.container.line`; `space.1` to `space.5`; `radius.box`, `radius.container`, `radius.connector`; `stroke.hairline`, `stroke.line`; `font.base`, `font.sm`, `font.md`, `font.lg`; `marker.md`; `jump.md`. Exact values in [data-model.md](./data-model.md).

## R7. Retired themes

**Decision**: `light@1`, `dark@1` and `mono@1` are removed from `BUILTIN`. A new code `ref.retired_theme` replaces `ref.unknown_theme` for exactly those three names; the hint says "use boxscape/default@1 (light, mono) or add boxscape/night@1 (dark)". No shim.
**Rationale**: owner confirmed no users. A distinct code lets agents fix old files mechanically.

## R8. Gradients (P3, not designed in detail)

**Sketch**: a `fill` value form `gradient(<angle>, <colour>, <colour>)`; a new `colour.*` token value kind holding a gradient; `gradient@1` override defining token values for `colour.fill.*`. Needs: value grammar, canonical round trip, schema, contrast on worst stop, renderer contract. **Recommendation**: split into feature 004 after this feature merges unless phases 1 to 6 finish with room. The spec keeps it P3 so it cannot block anything.

## R9. WCAG contrast test

**Decision**: relative luminance and ratio computed in test code with `f64`; `>= 4.5` required for every `fill.<hue>`/`ink.<hue>` pair and for `text` on `canvas`, `container.fill` and `fill.grey`, in each of default, default+vivid, default+night. Core stays float-free.

## R9a. Text on the vivid grey fill

**Finding (T033)**: `colour.text` (#1f2937) on vivid's grey fill (#64748b) measures 3.08. No single fill gives both white ink and `colour.text` 4.5 or better (white needs fill luminance at most 0.183; the dark text needs at least 0.274).
**Decision**: boxes draw `colour.ink.grey` on `colour.fill.grey`, never `colour.text`, so the `text` on `fill.grey` check applies to default and default+night only. The `ink` on `fill` check still covers vivid's grey. Contract rule 5 amended.


## R10. Measured compact size (T030)

Fixture: three top-level containers, each nesting two more containers, ten boxes in all. `[default, compact]` canvas area is 0.376 of the default's, well inside the provisional 70% threshold of SC-002, so no value or threshold changes.

## R8a. Gradient decision (T037)

Gradients stay out of this feature. The owner did not ask to include them, so FR-016, FR-017 and US6 remain marked as deferred to feature 004 (see spec Assumptions) and are outside the definition of done. The sketch in R8 is the starting point.
