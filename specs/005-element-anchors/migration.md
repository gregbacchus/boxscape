# Migration note: feature 005

Pre-1.0 breaking changes (Constitution, Governance). Filled in as tasks complete.

## What changes and how to keep the old result

| Change | Old | New | Keep old result |
|---|---|---|---|
| Spelling | `centre`, `colour`, `grey` | `center`, `color`, `gray` | rename (no aliases) |
| Meaning of `at` | top-left of the element | the element anchor point (default: center) | add `anchor: [start, start]` |
| No `at` in a `none` container | top-left at (0, 0) | anchor point at (0, 0) | add `anchor: [start, start]` |
| Unsized box | fitted to text, grey | width 160 (compact 120), height fitted, blue | `size: [fit, fit]`, class `gray`, or set `size.box.width: fit` and the fill |
| Fit container | spans from the origin to its farthest child | wraps tight bounds of its children | give it a fixed `size` |
| Relative `at` inside a fit container | allowed | `layout.cycle` | give the container a fixed size, or use fixed coordinates |
| Built-in themes | `default@1`/`@2`, `compact@1`/`@2` | `default@1`, `compact@1` with the new look | none (development stage) |

## Files with renamed tokens, classes or enum values

(Filled in by the rename tasks: list of files changed by category.)

## Fixtures and examples re-derived

(Filled in by tasks: fixture names, with the reason and the hand derivation.)

## Snapshots reviewed

(Filled in by tasks: each changed PNG, with a one-line verdict.)

## Deferred

A mode in which a container keeps existing content fixed in the world while it grows (pinned local origin) is not provided; see research R4.
