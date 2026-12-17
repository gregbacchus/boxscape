# Implementation Plan: Box Text Zones and Badges

**Branch**: `006-box-text-badges` | **Date**: 2026-12-18 | **Spec**: [spec.md](./spec.md)

## Summary

Two related additions to the `box` element, delivered in three phases that each leave the build green and are shippable alone:

1. **Phase 1, badge with a string value (US1).** `badge: "3"` draws a pill centered on the box's top-right outline point. It does not change the box's size, hangs outside it, extends the canvas, is painted above everything, and a connector attached to that anchor ends at the pill. Includes the part-styling infrastructure (`box::badge`), the default look, geometry `badges`, validation of positions per shape, and the overlap and crossing warnings.
2. **Phase 2, map forms (US2).** `text` and `badge` accept a map from position to a string or `{text, class, style}`; positions, per-shape validity, canonical form (reading order), `texts` geometry, zone placement at the box's own size, and zone styling (`box::zone`, `muted`, `small`).
3. **Phase 3, fit sizing (US3).** `size: fit` holds every zone plus padding and `text.gap`, with the lone-text extra gap, the centered-text rule, per-zone wrapping and the overflow warning.

Phase 4 (US4) is documentation and the skill, written with each phase and closed out at the end.

Design decisions and rejected alternatives: [research.md](./research.md). Behavioral contracts: [contracts/](./contracts/). Entities: [data-model.md](./data-model.md). Validation walkthrough: [quickstart.md](./quickstart.md).

## Technical Context

**Language/Version**: Rust stable, edition 2024, MSRV as in `Cargo.toml`.

**Primary Dependencies**: none added.

**Storage**: N/A.

**Testing**: unit tests beside code; hand-derived geometry fixtures (badge positions per shape, rounded corner, odd sizes, connector ends at a badge, zone placement, fit combinations, lone-corner gap, mixed font sizes); proptest for text/badge round-trip and canonical order; insta snapshots for the new examples; schema drift and doc-coverage tests extended.

**Target Platform**: as before; byte-identical results for documents that do not use the new forms (SC-005).

**Project Type**: library change (`boxscape-core`), `xtask` generators, docs/website, examples, tests. No CLI/MCP flag changes (INV-C5).

**Performance Goals**: no regression in the 5,000-element perf tests; zones and badges add at most nine texts and eight badges per box, each O(1) layout work.

**Constraints**: integer thousandths only; no panics in non-test code; text and badge lengths bounded by the existing limits; positions bounded by the nine names.

**Scale/Scope**: 1 new element-level type for a part map, 2 new selector parts (`::badge`, `::zone`), 1 new style property (`text.gap`), 1 new token (`radius.pill`), 2 built-in classes (`muted`, `small`) plus hue rules for badges, 2 new geometry fields (`texts`, `badges`), 3 new diagnostic codes (`schema.unsupported_position`, `schema.unsupported_property`, `layout.badge_overlap`), 1 reused (`route.crosses_element`).

## Constitution Check

| Principle / invariant | Status | Notes |
|---|---|---|
| I. Agent-first | ✅ | One vocabulary (the nine anchor names); errors list valid positions and say `start`/`end` belong to `anchor`; hints for every new code. |
| II. One core, thin frontends | ✅ | All logic in `boxscape-core`; CLI and MCP gain nothing. |
| III. Deterministic and pure | ✅ | Fixed reading order for maps, painting and output; integer arithmetic (R3, R6). |
| IV. Test-first | ✅ | Every task group starts with failing tests or fixtures (see tasks). |
| V. Contracts versioned | ✅ | Additive geometry fields (`texts`, `badges`), `schema_version` stays `"1"`; schemas regenerated; a plain string is byte-identical. |
| VI. Bounded resources | ✅ | At most nine texts and eight badges per box; work charged to `limit.work`; no new unbounded loops. |
| VII. Simplicity | ✅ | Reuses `anchors::anchor`, the slot-selector mechanism and the existing cascade; no new styling properties beyond `text.gap`; no inside-badge placement, no multi-line badges. |
| VIII. Exhaustive docs | ✅ | Reference entry and executed example for both value forms, every position, `text.gap`, `radius.pill`, `muted`/`small`, parts, each new code; coverage test extended. |
| INV-M1 | ✅ | A plain `text:` keeps its written form; `{center: X}` canonicalizes to `X` (R2). |
| INV-D1 | ✅ | Two resolutions are byte-identical; ordering is by position, not insertion. |
| INV-Q5 | ✅ | Doc-coverage test extended. |

Amends earlier specs: 002 `layout.md` (text placement of a box gains zones; the single text becomes the `center` zone), 002 `routes-and-jumps.md` (badges are obstacles of their element and move a connector's end), 003 theme rules (new parts `::badge`, `::zone`, classes `muted`/`small`, token `radius.pill`).

## Project Structure

```text
specs/006-box-text-badges/
  spec.md plan.md research.md data-model.md quickstart.md tasks.md
  contracts/ part-values.md text-zones.md badges.md badge-connectors.md
  checklists/ requirements.md
```

Source changes (by crate):

```text
crates/boxscape-core/src/model/element.rs        Position, Part, PartMap; Body::Box { text, badge }
crates/boxscape-core/src/model/from_node.rs      parse string | map | {text, class, style}; reading order; errors
crates/boxscape-core/src/validate/…              positions per shape; empty values; newline in badge; style allow-list
crates/boxscape-core/src/canon.rs                emit text/badge: string form when plain; reading order
crates/boxscape-core/src/theme/{selector,style,cascade}.rs   ::badge and ::zone parts, `text.gap`, part subject and effective style
crates/boxscape-core/src/theme/builtin/default.theme.yaml     badge look, hue rules on badges, muted/small, radius.pill
crates/boxscape-core/src/geom/anchors.rs         badge position list per shape (reuses `anchor`)
crates/boxscape-core/src/geom/layout.rs          zones (measure, fit, wrap, place), badge nodes and rects, canvas bounds, overlap warning
crates/boxscape-core/src/geom/layout/connect.rs  end at the badge; badges as obstacles
crates/boxscape-core/src/geom/result.rs          ElementGeometry.texts, .badges (BadgeGeometry)
crates/boxscape-core/src/render.rs, render/*     zones with part styles; badges painted last
crates/boxscape-core/src/diag.rs                 three new codes, hints, error examples
crates/xtask                                     docs generator entries; schemas
schemas/ examples/ website/ README.md .agents/skills/boxscape-format  docs and examples
```

## Phases

- **Phase A, parts and badge string (US1)**: parts infrastructure (selector `::badge`/`::zone`, part subject, effective part style), model `Part`/`PartMap` with the string form only for `badge`, position validity, default look and token, badge rect and geometry, canvas bounds, paint order, connector end and obstacles, overlap warning, example and docs.
- **Phase B, map forms (US2)**: parse and canonicalize maps and `{text, class, style}` for both, text-zone placement at the box's own size, `texts` geometry, `muted`/`small`, errors, examples and docs.
- **Phase C, fit sizing (US3)**: `text.gap`, zone measurement at each zone's own font, fit rule with lone-text and centered rules, wrapping within a row, overflow warning, fixtures.
- **Phase D, close-out (US4)**: reference regeneration, guide pages, skill, doc-coverage, snapshot review, gates.

## Complexity Tracking

| Item | Why needed | Simpler alternative rejected because |
|---|---|---|
| Parts (`::badge`, `::zone`) in the cascade | Badges and zones need classes and style per entry, and themes must restyle them | Inline-only styling cannot follow theme changes; new `badge.*` properties would duplicate `fill`, `padding`, `radius` |
| Zone fit via per-axis track rules | Several texts in one box must not overlap | Summing all texts over-sizes boxes; ignoring them clips |
| Badges outside the layout box | A badge straddles the edge and must not change sizes | Including badges in fit would make equal boxes differ |
