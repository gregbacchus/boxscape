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

(Filled in by tasks: fixture names, with the reason and the hand derivation.)

## Snapshots reviewed

(Filled in by tasks: each changed PNG, with a one-line verdict.)

## Deferred

A mode in which a container keeps existing content fixed in the world while it grows (pinned local origin) is not provided; see research R4.
