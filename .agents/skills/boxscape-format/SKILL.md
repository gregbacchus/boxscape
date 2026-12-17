---
name: boxscape-format
description: Write, validate, and canonicalize boxscape diagram files (*.boxscape.yaml). Use when creating or editing a diagram, theme, or example, or when interpreting boxscape diagnostics.
---

# Authoring boxscape diagrams

Full docs: `website/src/content/docs/format/` (guides) and `format/reference/` (generated). Working examples: `examples/` (all executed by tests). Schemas: `schemas/`.

## Write

0. Themes: `boxscape/default@1` is always applied first, so omit it or list it, the result is the same. Stack overrides after it: `compact@1` (spacing, radii, type), `vivid@1` and `night@1` (colors only). Color by hue class (`class: [blue]`; hues gray, blue, indigo, violet, green, amber, rose) or by token (`$color.fill.blue`), never hex, so a stack change recolors everything. Discover tokens with `boxscape_core::theme::token_listing`. `route.radius` rounds connector bends. `boxscape/light@1`, `dark@1` and `mono@1` are retired (`ref.retired_theme`).
1. First line: `boxscape: "0.1"`. Then `title`, `theme: [boxscape/default@1]`, `elements`, `connectors`.
2. Block-style YAML only, 2-space indent. No anchors, aliases, tags, merge keys, folded scalars. Flow style only for 2 to 4 scalars (`at: [10, 20]`) and empty collections.
3. Quote strings YAML might retype (`"yes"`, `"1e3"`, `"50%"`, `"web.right + 16"`). Scalars are never implicitly typed.
4. Every element and connector has an id (key): `^[A-Za-z][A-Za-z0-9_-]{0,63}$`, unique across the whole diagram.
5. Element types today: `box` (shapes `rectangle|rounded|ellipse|diamond|cylinder|cylinder-horizontal`), `text`, `container` (kinds `group|card|panel|lane`). Others are planned and rejected with a hint.
6. Position and size: `at: [x, y]`, `size: [w, h]` in diagram units (Y down). Values: `120`, `"50%"`, `"web.right + 16"`, and for sizes `fit|fill|auto`.
7. Connectors: `from`/`to` are `id.anchor[@fraction]` (fraction only on `top|right|bottom|left`). Route with `route.style` (`elbow|straight|curve`), `via`, `exit`, `enter`; ends with `ends.from|to`; `jumps: none|over|under`.
8. Connector ends on one side of an element are **spaced evenly** automatically (bare `a`, `a.right`). To share one point on purpose, give the ends the same explicit fraction (`a.right@0.5`). Declaration order never changes the result.
9. Routes have as many segments as the anchors need (no 3-segment limit). Steer with `route.via` waypoints, `route.stub`, or `route.segments` pins on interior segments; the warnings `route.crosses_element`, `route.overlap` and `route.marker_clearance` say when to.
10. Geometry resolution (`boxscape_core::geom::resolve`) is all or nothing: any error means no geometry and a full list of problems. Lengths are exact thousandths; see `format/resolving-geometry` and `format/reference/geometry`.
11. A child's `at` is measured in its parent's **content box** (inside the padding, below or beside the slot bands, which sit at the container's edge), not the parent's corner. `at: [x, "50%"]` centers a child across the parent whatever its size. Swim lanes: stack `kind: lane` containers (vertical `header` slot, centered) with a shared width, put steps at fixed x columns with y `"50%"`, and size each lane for its tallest step; `layout.overflow` states the content box size when one does not fit. Connectors cross lanes without a warning. See `examples/containers/swim-lanes.boxscape.yaml`.
12. Styling goes in themes, classes and `styles:` rules, not on every element. Tokens are `$color.line`, `$space.2`, and so on.
13. A box `badge` is a decoration: `badge: "3"` is a pill centered on the top-right outline point, never part of sizing or layout. Use a map for other positions or several badges (`badge: {top-right: "3", bottom-left: NEW}`), and `{text, class, style}` for a color (`class: [rose]`, or `style: {fill: "#be123c"}`). Rectangles and rounded boxes take the eight outline positions; ellipses, diamonds and cylinders take `top`, `right`, `bottom`, `left`. Positions are anchor names, never `start`/`end`. A connector to a badged anchor ends at the pill. See `examples/text/badge.boxscape.yaml`.
14. A box `text` is a string (center) or a map from position to text: `text: {top-left: Orders, center: Order service, bottom-right: {text: v2.4, class: [muted, small]}}`. Positions are the nine anchor names; a diamond or ellipse takes only `center`. A zone value is a string or `{text, class, style}` (style: text properties only). `size: fit` holds every text plus `text.gap` (default 8): a lone corner text deliberately leaves an extra gap on its opposite sides. A map holding only a plain `center` is canonicalized to the string. See `examples/text/zones.boxscape.yaml` and `zones-fit.boxscape.yaml`.

## Validate

Placement: `at` positions the element's *anchor point*; `anchor: [h, v]` (`start|center|end`, default `[center, center]`) chooses which point. A box with no `size` is `size.box.width` wide (160) by `size.box.height` (`fit`) and blue by default. A `fit` container wraps its children including negative coordinates (it pans); relative `at`/size to the container itself or outside it is `layout.cycle`. Spelling is en-US (`center`, `color`).

Validation returns every problem at once: stable `code`, `severity`, message, location (path, line, column) and usually a `hint` (nearest valid name or the valid list). Fix all errors in one pass, then re-validate. Warnings do not make a document invalid. Code table: `format/reference/errors`.

- Misspelled property or id: use the hint's "Did you mean".
- `ref.unknown_anchor`: the hint lists anchors valid for that shape.
- `value.cycle`: two relative values depend on each other; make one fixed.
- `limit.*`: shrink or split the diagram (limits are in `format/reference/limits`).

## Canonicalize

There is one canonical text per diagram: connectors sorted by id, `elements`/`children` in authored order (it is the auto-layout order), fixed property order, defaults omitted, comments kept. Example files must already be canonical. In tests, `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance` rewrites examples and expected files; review the diff before committing.

## When you change the format

Update, in the same change: the model and schema (`cargo xtask schemas`), the generated reference (`cargo xtask docs`), at least one example per new property/value (`tests/doc_coverage.rs` enforces this), the guides, and `README.md`. Then run `cd website && npm run build`.
