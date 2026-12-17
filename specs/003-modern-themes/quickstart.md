# Quickstart: validating feature 003

Run from the repository root on branch `003-modern-themes`.

1. **Default look, no theme**: resolve `examples/themes/default-look.boxscape.yaml`; effective box style has fill `#f1f5f9`, no stroke, radius 12; container stroke `#e2e8f0` width 1, radius 18; connector `route.radius` 10. (`cargo test -p boxscape-core --test theme_builtin_look`)
2. **Stack**: `theme: [boxscape/compact@1]` alone equals `[default, compact]`; padding is 12 not 24; colours unchanged. (`--test theme_stack`)
3. **Palette**: `class: [blue]` on a box gives fill `#dbeafe`; adding `boxscape/vivid@1` gives `#2563eb` with no diagram edit. (`--test theme_palette`)
4. **Rounding**: fixtures `examples/geometry/round-*.boxscape.yaml` match their `.geometry.json`, including `corners`; radius 0 fixtures are unchanged from feature 002. (`--test geom_conformance`, `--test geom_rounding_oracle`)
5. **Token listing**: listing for `[default, vivid]` contains every palette token, each with a purpose; `boxscape/vivid@1` is the origin of the colour tokens. (`--test token_listing`)
6. **Retired**: `theme: [boxscape/light@1]` fails with `ref.retired_theme` and a hint naming `boxscape/default@1`. (`--test theme_retired`)
7. **Contrast and purity**: `--test theme_contrast`, `--test theme_overrides_pure`.
8. **No stale names**: `grep -rn "boxscape/\(light\|mono\)@1\|boxscape/dark@1" . --exclude-dir=target --exclude-dir=node_modules --exclude-dir=.git` matches only the retirement diagnostic, its documentation, and the migration note.
9. **Gates**: fmt, clippy, test, doc, `cargo xtask docs` and `schemas` no drift, `cd website && npm run build`, release perf test.
