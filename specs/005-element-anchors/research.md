# Research: Element Anchors and Default Sizing

Decisions and rejected alternatives. IDs are cited by plan, contracts and tasks.

## R1. Name, shape and values of the property

**Decision**: `anchor: [h, v]`, a two-element array (like `at`, `size`), each element `start | center | end` (`start` = left/top, `end` = right/bottom). Optional on `box`, `text` and `container`; absent means `[center, center]`. A written value is preserved by canonical serialisation, even when equal to the default (the same rule as every other optional property; no normalisation of defaults).

**Why**: owner's answers (pair form, en-US `center`, name `anchor`); `start|center|end` is already the vocabulary of `align` and `justify`, so agents learn one set.

**Rejected**: `left|right|top|bottom` (different vocabulary per axis); a single string such as `top-left` (the connector anchor names; would make one property with two meanings); `origin`/`pivot` (owner kept `anchor`).

**Terminology**: *element anchor* (this property) versus *connector anchor* (existing named points, `geom/anchors.rs`, `contracts/anchors.md`). The reference pages, README and skill use these two terms. The Rust model type is `Place` with variants `Start`, `Center`, `End` (avoids `Anchor`, which is already the connector anchor type in `model/attachment.rs`).

## R2. Position arithmetic

`pos = at − offset(size)`, per axis, in thousandths, where `offset` is `0` (start), `rdiv(size, 2)` (center, round half away from zero, the existing P-div helper) or `size` (end). `size` is the final border-box size after min/max clamping. The position is then clamped to ±1,000,000 units by the existing overflow check.

**`at` values**: `Fixed`, `Token` and `Percent` give a coordinate in the parent's local space (percent of the parent's content size, as today). A `Relative` value gives a diagram-space coordinate converted into local space (as today). In every case the value is the coordinate of the **anchor point**.

**A `Relative` size** (`size: [b.right, ...]`, the distance to a reference) is measured from the anchor point's coordinate (the `at` coordinate on that axis), never below 0, so that size does not depend on position and no cycle appears: `size = max(0, reference − at_coord)`. With `start` this equals today's behavior; with `center` or `end` the box extends to both sides or backwards from the anchor point by that size. If the element has no `at`, the coordinate is the container local origin (0).

**Rejected**: measuring from the box start (a position↔size cycle for center/end).

## R3. Elements without `at`

Elements in `none`-mode containers with no `at` were placed at (0, 0) by `plan_none`. They are now placed with their anchor point at (0, 0): `pos = −offset(size)`, per axis. This is the owner's choice ("literally anchor at (0, 0)"). Stack, flow and grid children keep their arrangement and ignore `anchor`. Slot elements have no `anchor` (slots have no `at`).

## R4. Panning containers (owner request)

**Impact analysis** (the owner asked for this to be thought through):

- A tight-bounds, panned container makes "put things anywhere, container wraps them" work, and is already how the root canvas behaves (`canvas.size: auto`).
- **Stability of other elements.** Child coordinates are measured from the local origin, so adding or removing an element never changes any other child's `at`. What the author may need to adjust is the *container's own placement*: with a box-anchored container, growing it on the left moves its left edge (for `start`) or both edges (for `center`), so the world position of existing content can shift by the growth. This costs at most one edited line (the container's `at`), not a coordinate change in every child. A switch that pins the local origin in the world instead (so existing content never moves) was considered and **deferred**: it needs a second meaning of the container's `at`, and the owner described it only as "maybe controlled". Record in migration and keep as a future option.
- **Mixed children.** In-flow children (stack/flow/grid) keep starting at the local origin, so a container of only flow children is unchanged; explicit children and no-`at` children add to the bounds on both sides.
- **Overflow.** A panned axis can never overflow, so `layout.overflow` is not produced on that axis. A fixed or `fill` or percent axis keeps today's behavior.
- **Relative references.** A child referencing an element **outside** the container (or the container or an ancestor) makes the container's origin depend on the child and the child on the origin: an implicit equation, reported as `layout.cycle` with a precise hint (give the container a fixed size on that axis, use fixed coordinates, or reference a sibling). A reference to an element **inside** the same container (a sibling or its descendant, the common "next to that box" pattern, as in `nested-cards`) is fine: both ends move with the container's origin, so the child's local coordinate is the target's local coordinate plus the offset. Implementation: a `local_coord(target, ancestor)` walk that sums `pos` and `content_offset` of the intermediate containers instead of going through `abs`.
- **Percent children.** A percent `at` or size inside a fit axis was already `layout.cycle`; unchanged.
- **min/max-size.** The box is clamped after wrapping; surplus space is added after the bounds on the end side. The local origin stays at `padding − bounds.start`.
- **Slots.** Reserved slot bands are outside the content box and are unaffected; slot content that is wider than the bounds still widens the container (existing rule).
- **Connectors, canvas.** Connector waypoints and label positions are in the owning container's space; the owner is the diagram, which does not pan from its own origin, so they are unaffected. Waypoints given in a container's space are anchored to the container's local origin as today.

**Algorithm** (`natural` of a container, per axis): `lo` and `hi` are the minimum start and maximum end over (a) the in-flow plan rectangles (for non-`none` modes `lo = 0` and `hi = plan.extent`, exactly as today; for `none` the rectangles themselves, which may start at negative coordinates) and (b) explicit children boxes. With no children, `lo = hi = 0`. `extent = hi − lo`; the natural size is `extent + content_inset`. Pan shift `s = −lo` is added to the content offset of the container on a `fit` axis (`Rule::Fit` and `auto`).

**Rejected**: (a) never panning (negative coordinates always overflow; cannot "put stuff anywhere"); (b) a boolean switch now (YAGNI, no concrete need beyond the owner's "maybe").

## R5. Theme-driven default box size

New token namespace **`size`**. Tokens `size.box.width` and `size.box.height`. Values: a non-negative number (a fixed length in diagram units) or the keyword `fit`. Default theme: `160` and `fit`. `compact`: width `120`. `vivid` and `night` do not touch them.

The default applies **per axis, only when the box has no `size` property**. When `size` is written, its entry for the axis is authoritative (including `fit`, `auto`, `fill`).

`rule()` returns the default for a `box` with `size` absent. Alignment `stretch` treats such an axis as unset (the author did not fix it), so default-sized boxes still stretch in `align: stretch`, same as before; `Rule::Fixed` is returned with a flag `from_default`. Text elements and containers do not read the tokens.

**Where the tokens live**: `tokens.rs` namespaces list gains `size`; `check_definition` accepts a number or `fit` for `size.*`; the token catalogue (`theme/catalogue.rs`) lists them with kind `size`, so they appear in the token listing with purpose strings (INV-Q5). Inline `tokens:` in a diagram can override them (fixtures use this).

**Rejected**: a style property `size` (style properties are not placement data; FR-008); engine constants (owner wants a theme value).

## R6. Blue default

The default theme's `box` rule uses `$colour.fill.blue`/`$colour.ink.blue` (after the rename: `$color.fill.blue`, `$color.ink.blue`) instead of grey. The grey/gray class stays. `vivid` and `night` already define blue pairs, so unstyled boxes pick up their blue. Contrast of default and night blue pairs is checked by the existing contrast test (extended).

## R7. Theme versions

Per the owner: edit in place, one version each: `default@1`, `compact@1`, `vivid@1`, `night@1`. Delete `default-v2.theme.yaml` and `compact-v2.theme.yaml`, move their content into `default.theme.yaml` and `compact.theme.yaml` (version 1), change `BASE` to `boxscape/default@1`, drop the `@2` entries. `RETIRED` hints change to `@1`. Existing pins `@2` in examples, tests and docs are rewritten (grep). The "pinned theme text" test (`theme_builtin_pinned.rs`) hash is regenerated deliberately (the hashes exist to detect accidental edits; this edit is intentional and reviewed).

## R8. Spelling (en-US)

**Inventory** (from grep, 2026-12-18): `centre` 530 occurrences, `colour` 662, `grey` 77 (plus `behaviour`, `normalis*`, `canonicalis*`, `serialis*`, `neighbour`) across about 120 files.

**Approach**: a mechanical, ordered rewrite in one commit before any behavior change, followed by a guard test.

1. Word-level replacements, applied to code, schema sources, themes, examples, expected JSON/YAML, docs, specs and website: `centre→center`, `colour→color`, `grey→gray`, `behaviour→behavior`, `neighbour→neighbor`, `-ise/-isation` family only for the words found by the inventory (`normalise`, `canonicalise`, `serialise`, `deserialise`, `initialise`, `recognise`, `organise`, `optimise`, `summarise`, `visualise`, `customise`, `colourise`), with capitalised and plural forms.
2. Compound identifiers (`colour.fill.grey` → `color.fill.gray`, `text.colour` → `text.color`, `.grey` class → `.gray`, `Align::Centre` → `Align::Center`, anchor name `centre` → `center`).
3. Do **not** touch: external names (crate or library names, HTML/SVG/CSS attributes already en-US), git history, `target/`, `node_modules/`, `website/dist/`, lockfiles; and past specs' *historical Clarification text that quotes the owner* is rewritten too, since the whole project is one language (specs are documentation, not history).
4. Rename-sensitive data is regenerated rather than edited by hand: JSON schemas (`cargo xtask schemas`), reference pages (`cargo xtask docs`), snapshots (insta review).
5. Hash-pinned built-in theme text and conformance expected files are re-derived by running the tests and **reviewing the diff** (it must be purely the rename).

**Diagnostics for old spellings (FR-029)**: a static table `OLD_SPELLINGS: [(&str, &str); N]` in core (`centre→center`, `colour→color`, `grey→gray`, and the dotted compounds) feeds the existing `nearest`/"did you mean" hint code paths for unknown enum values (`schema.bad_enum`), unknown properties (`schema.unknown_property`), unknown tokens/classes. The hint begins "Spelling is en-US: use 'center'." No alias is accepted.

**Guard (FR-031)**: a test walks `schemas/`, built-in themes, `examples/`, generated reference and `website/src/content` (excluding `examples/errors/*` files that deliberately show an old spelling for FR-029, listed in an allow-list file) and fails on a word list.

## R9. Resolved geometry publishes the local origin

`ElementGeometry.origin: Option<Point>` is present on containers only (diagram space). Additive; the result `schema_version` stays `"1"` (INV-C3: only added fields). Fixtures with containers (11) get the line added by hand-derivation: content-box corner shifted by the pan.

## R10. Conformance fixtures keep their numbers

The 95 files in `examples/geometry/` use `./plain.theme.yaml`. That theme gains `tokens: size.box.width: fit, size.box.height: fit` (the engine's old behavior) and every fixture that has `at` gains `anchor: [start, start]` where its expected JSON was derived with top-left meaning. Expected JSON numbers stay unchanged except: containers (new `origin`, tight bounds when children are offset) and any fixture whose container had explicit children away from the origin. These are re-derived by hand and listed in `migration.md`. New fixtures cover the nine anchors, odd sizes, panning, no-`at`, relative size, and the new tokens.

## R11. Examples and PNG snapshots

Examples that use `at` (about 10) or unsized boxes (all) change look. Each example's image is reviewed individually by viewing the new PNG against the old (the `visual` test shows previous, new and diff). Examples that depended on top-left `at` get an explicit anchor where the old placement is the point being taught; others are updated to the new default and their text re-explained.

## R12. Out of scope, recorded

A world-pinned panning mode, new alignment properties, container default size tokens, `anchor` on connector labels (they have their own placement), `text` default size tokens.

## R13. Format version

The document header `boxscape: "0.1"` is **not** bumped. The owner stated the product is in development; the breaking changes are recorded in `migration.md` and the generated schemas change under INV-C1. Bumping would touch every example and fixture for no consumer benefit. Revisit at the first release.

## R14. `fit` as a token value

`size.box.height: fit` is a text token. When an element writes `size: [$size.box.width, $size.box.height]`, `rule()` reads the token's value: a number gives a fixed size, `fit` gives `fit`, anything else is the existing "not a number is 0" behavior. (Contract D4.)
