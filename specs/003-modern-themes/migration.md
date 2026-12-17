# Migration note: feature 003

Files that named a retired built-in (`light@1`, `dark@1`, `mono@1`) when the feature began. Each is updated as its task completes; fixtures re-derived because of the new baseline are listed at the end.

```text
.agents/skills/boxscape-format/SKILL.md
crates/boxscape-core/src/theme/extends.rs
crates/boxscape-core/tests/conformance/us3-bad-theme/diagnostics.json
crates/boxscape-core/tests/conformance/us3-theme-switch/canonical.boxscape.yaml
crates/boxscape-core/tests/conformance/us3-theme-switch/input.boxscape.yaml
crates/boxscape-core/tests/conformance/us4-containers/canonical.boxscape.yaml
crates/boxscape-core/tests/conformance/us4-containers/input.boxscape.yaml
crates/boxscape-core/tests/conformance/us5-fanout/canonical.boxscape.yaml
crates/boxscape-core/tests/conformance/us5-fanout/input.boxscape.yaml
crates/boxscape-core/tests/conformance/us9-three-errors/input.boxscape.yaml
crates/boxscape-core/tests/connectors.rs
crates/boxscape-core/tests/geom_perf.rs
crates/boxscape-core/tests/perf.rs
crates/boxscape-core/tests/support/generate.rs
crates/boxscape-core/tests/theme_builtin_pinned.rs
crates/boxscape-core/tests/theme_cascade.rs
crates/boxscape-core/tests/theme_extends.rs
crates/boxscape-core/tests/theme_switch.rs
crates/boxscape-core/tests/value_static.rs
examples/connectors/fan-out.boxscape.yaml
examples/connectors/markers-routes-jumps.boxscape.yaml
examples/containers/nested-cards.boxscape.yaml
examples/layout/containers-and-sizing.boxscape.yaml
examples/shapes/anchors.boxscape.yaml
examples/shapes/text-wrapping.boxscape.yaml
examples/styling/container-scoped.boxscape.yaml
examples/styling/properties-and-tokens.boxscape.yaml
examples/themed/architecture-dark.boxscape.yaml
examples/themed/architecture-light.boxscape.yaml
examples/themes/acme.theme.yaml
specs/001-diagram-file-format/contracts/theme-rules.md
specs/001-diagram-file-format/data-model.md
specs/001-diagram-file-format/tasks.md
website/src/content/docs/format/reference/errors.md
website/src/content/docs/format/reference/examples.md
website/src/content/docs/format/reference/themes.md
website/src/content/docs/format/versioning.mdx
```

## Fixtures re-derived

None. All 38 geometry fixtures now list `./plain.theme.yaml` (and `container-slots` keeps `slots.theme.yaml`, extended with the same resets). With it, every number in every `*.geometry.json` is identical to feature 002 (SC-003). Only four expected files changed, and only in `location.line` values, because the fixture header gained theme lines: `edge-coincident-ends`, `edge-collinear-overlap`, `edge-short-final-segment`, `text-wrap` (+3 lines each, checked by diff).

## Other migrations

- Tokens removed with the old themes: `colour.surface` -> `colour.fill.grey`, `colour.panel` -> `colour.container.fill`, `colour.accent` -> `colour.ink.blue`, `stroke.thin` -> `stroke.hairline`, `stroke.thick` -> `stroke.line`, `radius.md` -> `radius.box`. Applied across examples, conformance cases and guides.
- `examples/themed/architecture-light` -> `architecture-default`; `architecture-dark` -> `architecture-night-pending`, then (T035) `architecture-night` on `boxscape/night@1`.
- `examples/themes/acme.theme.yaml` rewritten for the new tokens.
- `theme_switch.rs` compares the default with a custom theme.
- Stale-name sweep (T041, quickstart step 8): the only remaining matches are the retirement diagnostic and its example, the generated reference, the `themes-and-palette` guide, the boxscape-format skill, tests of the retirement, and historical text in feature 001 `tasks.md`.
