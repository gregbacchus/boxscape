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

_None yet._
