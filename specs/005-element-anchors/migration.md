# Migration note: feature 005

Pre-1.0 breaking changes (Constitution, Governance). Filled in as tasks complete.

## Baseline and inventory (T001, T002)

Baseline before the feature: `cargo fmt --check`, `clippy -D warnings` clean; 462 tests passing; 119 PNG snapshots; 95 geometry fixture files.

Inventory of old spellings (words in `OLD_SPELLINGS`, by occurrences before the rename): `colour` 662 (+ `colours`, `recolour`), `centre` 530 (+ `centres`, `topcentre`, `bottomcentre`), `grey` 77, `catalogue` 80, `behaviour` 32, `licence` 20, `normalise` family 8, `serialise` family 17, `canonicalise` family 12, `neighbour` 5, others once or twice. 225 files changed; two files renamed (`theme/catalogue.rs` to `catalog.rs`, `tests/error_catalogue.rs` to `error_catalog.rs`).

## What changes and how to keep the old result

| Change | Old | New | Keep old result |
|---|---|---|---|
| Spelling | `centre`, `colour`, `grey` | `center`, `color`, `gray` | rename (no aliases) |
| Meaning of `at` | top-left of the element | the element anchor point (default: center) | add `anchor: [start, start]` |
| No `at` in a `none` container | top-left at (0, 0) | anchor point at (0, 0) | add `anchor: [start, start]` |
| Unsized box | fitted to text, gray | width 160 (compact 120), height fitted, blue | `size: [fit, fit]`, class `gray`, or set `size.box.width: fit` and the fill |
| Fit container | spans from the origin to its farthest child | wraps tight bounds of its children | give it a fixed `size` |
| Relative `at` inside a fit container | allowed | `layout.cycle` | give the container a fixed size, or use fixed coordinates |
| Built-in themes | `default@1`/`@2`, `compact@1`/`@2` | `default@1`, `compact@1` with the new look | none (development stage) |

## Files with renamed tokens, classes or enum values

Phase 1 (T003 to T008) changed, with no behavior change: Rust sources and tests, built-in themes, examples, conformance inputs and expected files, generated schemas and reference pages, website guides, README, skills (except the tool-managed `speckit-*`), earlier specs. Reviewed diffs that were more than a pure rename:

- `tests/conformance/us3-bad-theme/diagnostics.json`: columns and lengths shrink by 1 where a `colour` token is underlined (the word is one letter shorter), and the token list in a hint re-sorts (`gray` sorts before `green`).
- `examples/themes/palette-tokens.boxscape.yaml`: canonical order of the box ids changes (`gray` before `green`).
- `theme_builtin_pinned.rs` hashes refreshed deliberately (the theme text changed by the rename only).
- Two PNG snapshots changed because visible text changed: `shapes/anchors` (labels `top-center`, `center`, ...) and `themes/palette-tokens` (box label `Gray`); both new images were viewed, nothing else moved.

## Fixtures and examples re-derived

**Existing geometry fixtures (`examples/geometry/*.boxscape.yaml`, about 50).** Every element got `anchor: [start, start]` so the old hand derivations of positions still hold (the file default is now center). The test harness (`tests/geom_common`) applies the same top-left reading to inline documents that do not set `anchor`; tests of the default and of each anchor use the `*_raw` helpers. The `plain.theme.yaml` fixture theme sets `size.box.width` and `size.box.height` to `fit` so box sizes in fixtures are unchanged. Only three expected files changed, and only in `line` values, because anchor lines were inserted (`edge-coincident-ends`, `edge-collinear-overlap` +3, `edge-short-final-segment` +2), checked against the inserted-line counts.

**Container fixtures (T029).** Eleven expected files gained the new `origin` field and nothing else (`container-slots`, `edge-cross-container`, `edge-empty-fit`, `edge-fill-none`, `fill-min-max`, `fill-remainder`, `grid`, `layout-flow-order`, `layout-justify-align`, `stack-column`, `stack-row`). Each `origin` equals the container's content-box corner, as the contract says for an axis that does not pan; verified by script against the `content` rectangle of each container. No box, abs, content or anchor value moved.

**New fixtures, hand-derived first (comment block in each file).** `anchor-all-nine` (x = 100 - {0, 20, 40}, y = 100 - {0, 10, 20} for the nine anchors of a 40 x 20 box), `anchor-no-at` (anchor point at the local origin), `pan-add-left` (bounds x -50..70 gives width 120, pan 50, origin (50, 0)). The expected JSON was first emitted by the resolver and then compared number by number with the derivation; every value matched.

**Examples.** Absolute-position examples that meant "top-left" got `anchor: [start, start]` (`connectors/fan-out`, `markers-routes-jumps`, `rounded-elbows`, `containers/nested-cards`, `layout/containers-and-sizing`, `shapes/anchors`, `shapes/text-wrapping`, `styling/container-scoped`, `themed/architecture-*`, `themes/*`, `basic/three-boxes`); where the 160 default width made boxes collide they also got an explicit `size` (`fan-out`, `palette-classes`, `architecture-*`, `nested-cards`, `containers-and-sizing` grid cells, `palette-tokens` swatches `[fit, fit]`). New example `layout/default-box-sizes`. `errors/layout.cycle.invalid.yaml` gained a panning-container case.

## Snapshots reviewed

Reviewed by viewing montages of old and new, plus an ImageMagick silhouette comparison (thresholded masks) over all 107 changed default and authored snapshots.

- **Pure fill change (about 88 images):** same silhouette, gray to blue. Accepted.
- **Unchanged after the example fixes:** `themes/compact`, `night`, `services`, `stacked`, `vivid`, `palette-tokens` (no `.snap.new` produced).
- **Layout changed, new image viewed and fine:** `connectors/fan-out` (boxes 100 wide, no overlap), `themes/palette-classes`, `themed/architecture-default` and `-night` (boxes 120 x 50), `containers/nested-cards` (cards 110 x 40), `layout/containers-and-sizing` (grid cells 60 wide; the flow header overlap and the clipped `two` label are as in the old image), `styling/container-scoped`, `themes/default-look` (the service now sits centered in its fit container, the panning case), `themes/legacy`, `shapes/text-wrapping`, `styling/properties-and-tokens`.
- **Geometry images rendered under the default theme (default-width boxes):** `geometry/text-wrap`, `geometry/text-measure`; wider boxes, text unchanged.
- **Tiny differences (fill and edge pixels):** `geometry/markers-all`, `jump-shapes`, `anchors-all-shapes`, `route-pins`, `shapes/anchors`, `connectors/markers-routes-jumps`.
- **New:** `layout/default-box-sizes`, `geometry/anchor-all-nine`, `anchor-no-at`, `pan-add-left` (each matches its hand derivation).
- Snapshots were accepted with `INSTA_UPDATE=always` only after these reviews, not blind.

## Deferred

A mode in which a container keeps existing content fixed in the world while it grows (pinned local origin) is not provided; see research R4.
