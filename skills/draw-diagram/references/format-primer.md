# Format primer

The shapes of a diagram, the colors you can ask for, and the limits you must stay inside. The tables below are generated from the tool itself, so they are always current.

## Element types

<!-- boxscape:generated element-types -->
| Element | Value | Meaning |
|---|---|---|
| `box` | `shape: rectangle` | box shape |
| `box` | `shape: rounded` | box shape |
| `box` | `shape: ellipse` | box shape |
| `box` | `shape: diamond` | box shape |
| `box` | `shape: cylinder` | box shape |
| `box` | `shape: cylinder-horizontal` | box shape |
| `container` | `kind: group` | container kind |
| `container` | `kind: card` | container kind |
| `container` | `kind: panel` | container kind |
| `container` | `kind: lane` | container kind |
| `text` | | free text |
| `table` | | grid with declared columns and rows |
| `entity` | | database table with typed columns and keys |
<!-- /boxscape:generated -->

## Hue classes

Color with a hue class, never a hex value, so a theme change recolors everything.

<!-- boxscape:generated hue-classes -->
| Hue | Use |
|---|---|
| `gray` | `class: [gray]` |
| `blue` | `class: [blue]` |
| `indigo` | `class: [indigo]` |
| `violet` | `class: [violet]` |
| `green` | `class: [green]` |
| `amber` | `class: [amber]` |
| `rose` | `class: [rose]` |
<!-- /boxscape:generated -->

## Theme tokens

Tokens named in a theme or a diagram's `tokens:` map; reference one as `$name`.

<!-- boxscape:generated theme-tokens -->
| Token | Kind | Default | Purpose |
|---|---|---|---|
| `$color.canvas` | Color | `#ffffff` | Background of the whole diagram. |
| `$color.container.fill` | Color | `#f8fafc` | Fill of containers (groups, cards, panels, lanes). |
| `$color.container.line` | Color | `#e2e8f0` | Subtle outline of containers. |
| `$color.fill.amber` | Color | `#fef3c7` | Fill of the amber hue; the neutral hue is the default box fill. |
| `$color.fill.blue` | Color | `#dbeafe` | Fill of the blue hue; the neutral hue is the default box fill. |
| `$color.fill.gray` | Color | `#f1f5f9` | Fill of the gray hue; the neutral hue is the default box fill. |
| `$color.fill.green` | Color | `#d1fae5` | Fill of the green hue; the neutral hue is the default box fill. |
| `$color.fill.indigo` | Color | `#d3cbe7` | Fill of the indigo hue; the neutral hue is the default box fill. |
| `$color.fill.rose` | Color | `#ffe4e6` | Fill of the rose hue; the neutral hue is the default box fill. |
| `$color.fill.violet` | Color | `#ede9fe` | Fill of the violet hue; the neutral hue is the default box fill. |
| `$color.ink.amber` | Color | `#1f2937` | Text color for use on the amber fill. |
| `$color.ink.blue` | Color | `#1f2937` | Text color for use on the blue fill. |
| `$color.ink.gray` | Color | `#1f2937` | Text color for use on the gray fill. |
| `$color.ink.green` | Color | `#1f2937` | Text color for use on the green fill. |
| `$color.ink.indigo` | Color | `#1f2937` | Text color for use on the indigo fill. |
| `$color.ink.rose` | Color | `#1f2937` | Text color for use on the rose fill. |
| `$color.ink.violet` | Color | `#1f2937` | Text color for use on the violet fill. |
| `$color.leader` | Color | `#a8b4c6` | Callout lead-line color; quieter than connectors. |
| `$color.line` | Color | `#566681` | Connector line color. |
| `$color.text` | Color | `#1f2937` | Default text color on the canvas and on containers. |
| `$color.text-muted` | Color | `#64748b` | Quiet text such as connector labels and captions. |
| `$font.base` | Text | `Inter` | Default font family. |
| `$font.lg` | Number | `18` | Large text size. |
| `$font.md` | Number | `14` | Body text size. |
| `$font.sm` | Number | `12` | Small text size. |
| `$jump.md` | Length | `8` | Line-jump (hop) size. |
| `$marker.leader` | Length | `5` | Size of the marker at the target of a callout's lead-line. |
| `$marker.md` | Length | `10` | Connector end-marker size. |
| `$radius.box` | Length | `14` | Corner radius of boxes. |
| `$radius.connector` | Length | `10` | Radius of rounded connector bends (`route.radius`). |
| `$radius.container` | Length | `20` | Corner radius of containers. |
| `$radius.pill` | Length | `999` | Corner radius of a badge: larger than half its height, so the ends are fully round. |
| `$size.box.height` | Size | `fit` | Height of a box that has no `size`: a length, or `fit` for the text height. |
| `$size.box.width` | Size | `160` | Width of a box that has no `size`: a length, or `fit` for the text width. |
| `$size.callout.max-width` | Size | `200` | Width above which callout text wraps: the default `max-width` style of callouts. |
| `$size.table.max-width` | Size | `360` | Width above which the columns of a table or entity wrap: the default `max-width` style. |
| `$space.1` | Length | `4` | Smallest spacing step. |
| `$space.2` | Length | `8` | Small spacing step. |
| `$space.3` | Length | `16` | Medium spacing step: padding inside boxes and slot bands. |
| `$space.4` | Length | `28` | Large spacing step: padding and gap inside containers. |
| `$space.5` | Length | `32` | Largest spacing step. |
| `$stroke.hairline` | Length | `1` | Thinnest line: container outlines. |
| `$stroke.line` | Length | `1.6` | Connector line width. |
<!-- /boxscape:generated -->

## Limits

A diagram over a limit fails with the listed diagnostic code.

<!-- boxscape:generated limits -->
| Limit | Default | Diagnostic |
|---|---|---|
| `size_bytes` | 4194304 | `limit.size` |
| `depth` | 32 | `limit.depth` |
| `elements` | 20000 | `limit.elements` |
| `connectors` | 20000 | `limit.connectors` |
| `string_bytes` | 65536 | `limit.string` |
| `waypoints` | 64 | `limit.waypoints` |
| `rules_per_layer` | 5000 | `limit.rules` |
| `extends_depth` | 8 | `limit.extends_depth` |
| `svg_bytes` | 262144 | `limit.svg` |
| `ref_depth` | 64 | `limit.ref_depth` |
| `work` | 50000000 | `limit.work` |
<!-- /boxscape:generated -->

## Diagnostic codes

If `resolve.overflow` points at `canvas`, reduce the fixed canvas size or move diagram content closer together and reduce the `space.canvas` margin as needed.

Every diagnostic code, its default severity and what it means.

<!-- boxscape:generated error-codes -->
| Code | Severity | Meaning |
|---|---|---|
| `syntax.tab` | Error | A tab character was used for indentation. Indentation is spaces only. |
| `syntax.bom` | Warning | The file starts with a byte-order mark. It is ignored; remove it to be canonical. |
| `syntax.crlf` | Warning | The file uses CRLF line endings. They are accepted and normalized to LF. |
| `syntax.indent` | Error | Indentation is inconsistent or unexpected for the structure. |
| `syntax.unterminated_string` | Error | A double-quoted string was not closed before the end of the line. |
| `syntax.bad_escape` | Error | A double-quoted string contains an escape sequence the format does not define. |
| `syntax.encoding` | Error | The document is not valid UTF-8. |
| `yaml.anchor` | Error | YAML anchors (`&name`) are not part of the format. |
| `yaml.alias` | Error | YAML aliases (`*name`) are not part of the format. |
| `yaml.merge` | Error | YAML merge keys (`<<`) are not part of the format. |
| `yaml.tag` | Error | YAML tags (`!tag`, `!!type`) are not part of the format; scalars are never implicitly typed. |
| `yaml.flow` | Error | Flow style (`[...]`, `{...}`) is only allowed for pairs of two to four scalars and for empty collections. |
| `yaml.multidoc` | Error | More than one YAML document in the file. |
| `yaml.directive` | Error | A YAML directive (`%YAML`, `%TAG`) was found. |
| `yaml.duplicate_key` | Error | The same key appears twice in one mapping. |
| `yaml.complex_key` | Error | A mapping key is not a plain or quoted scalar. |
| `yaml.folded` | Error | Folded and literal block scalars (`>`, `|`) are not part of the format. |
| `schema.unknown_property` | Error | A property is not defined at this position. The hint names the nearest valid property. |
| `schema.missing_property` | Error | A required property is missing. |
| `schema.wrong_type` | Error | A value has the wrong type, for example a list where a string is required. |
| `schema.bad_enum` | Error | A value is not one of the allowed values. The hint lists them. |
| `schema.bad_value` | Error | A value is of the right type but not acceptable, for example a fraction on a non-side anchor. |
| `schema.unsupported_position` | Error | A badge or text position the box's shape does not have, for example a badge at `center` or a diamond's `top-left`. The hint lists the positions the shape accepts. |
| `schema.unsupported_property` | Error | A style property that a text zone or badge does not accept. The hint lists the properties it does. |
| `version.missing` | Error | The `boxscape` version property is absent. Nothing else is interpreted. |
| `version.unsupported` | Error | The format version is malformed or has a major version this tool does not read. Nothing else is interpreted. |
| `version.unknown_property` | Warning | A property unknown to this tool appears in a document with a newer minor version; it is ignored. |
| `id.invalid` | Error | An id does not match `^[A-Za-z][A-Za-z0-9_-]{0,63}$`. |
| `id.duplicate` | Error | An id is used twice. Ids are unique across the whole diagram, including nested elements. |
| `ref.unknown_element` | Error | A reference names an element that does not exist. The hint offers the nearest id. |
| `ref.unknown_slot` | Error | A reference names a slot the target container does not have. |
| `ref.unknown_row` | Error | A reference names a row or cell that does not exist, or its element is not a table or entity. |
| `ref.unknown_anchor` | Error | A reference names an anchor the target shape does not have. The hint lists the valid anchors. |
| `ref.unknown_class` | Warning | A class is applied to an element or connector but no rule in any layer selects it. |
| `ref.unknown_token` | Error | A `$token` reference names a token that no theme or diagram defines. |
| `ref.retired_theme` | Error | A `theme` entry names a built-in theme that was removed (`light`, `dark` or `mono`). The hint names the replacement. |
| `ref.unknown_theme` | Error | A `theme` entry is neither a built-in theme nor a resolvable `./` path. |
| `ref.unknown_icon` | Error | An icon reference names an icon that does not exist. |
| `ref.unknown_participant` | Error | A step or group of a sequence names a participant that is not declared. |
| `sequence.not_active` | Error | A message ends an activation of a participant that has none. |
| `sequence.lifetime` | Error | A message involves a participant before it is created or after it is destroyed. |
| `sequence.reply_without_call` | Warning | A reply answers no earlier call between the two participants. |
| `icon.pack_not_installed` | Error | A `brand:` icon is used and the brand icons are not installed. |
| `ref.unresolved_external` | Error | A `./` theme path could not be loaded by the resolver. |
| `value.bad_form` | Error | A value does not match any value form for this property. |
| `value.cycle` | Error | Relative values form a cycle, such as `a.right` depending on `b.left` depending on `a.right`. |
| `value.unresolvable` | Error | A relative value cannot be resolved to a number. Reserved for the layout feature. |
| `value.axis` | Error | A reference uses an anchor with no coordinate on the requested axis. Reserved for the layout feature. |
| `number.precision` | Error | A number has more than three decimal places. |
| `number.range` | Error | A number is outside the supported range. |
| `anchor.fraction_range` | Error | A `@fraction` is outside 0 to 1. |
| `anchor.empty_slot` | Error | A reference names an empty slot. Reserved for the layout feature. |
| `anchor.name_collision` | Error | A custom SVG declares an anchor with the name of a built-in anchor. |
| `anchor.coincident` | Warning | Two connectors attach to the same point on one element without equal explicit fractions. Raised on load for different spellings of one point and again when geometry is resolved for points within 0.5 units. |
| `layout.cycle` | Error | A size or position depends on itself, through a percentage of a content-fit parent or a relative reference. Every element in the cycle is named. |
| `layout.overflow` | Warning | A child lies outside its parent's content box and the parent does not clip. |
| `layout.text_overflow` | Warning | A word is wider than the available width, or the text is taller than its box. |
| `layout.badge_overlap` | Warning | A badge covers the box's own text block. Move the badge to another position or give the box more room. |
| `layout.callout_overlap` | Warning | A callout with a position covers an element, connector, label or another callout. |
| `layout.callout_no_space` | Warning | No free position was found for an automatically placed callout. |
| `slot.unknown` | Error | A container has a slot its kind does not define. |
| `route.overlap` | Warning | Two connectors run along the same line over a positive length. Raised when geometry is resolved; connectors that share an explicit attachment point overlap by design. |
| `route.crosses_element` | Warning | A resolved route passes through the interior of an element that is neither an endpoint nor an ancestor of one. The route is not changed. Curves are not checked. |
| `route.bad_segment` | Error | A segment index is out of range for the route, or segments are set on a non-elbow route. |
| `route.marker_clearance` | Warning | The final segment of a connector is shorter than its end marker, so the marker's outline reaches back past the segment's start. The path is not shortened. |
| `resolve.overflow` | Error | A length or intermediate result left the permitted range of 1,000,000 diagram units during geometry resolution. |
| `text.font_substituted` | Warning | The requested font family is not a reference family; a reference family was used for measurement. |
| `theme.cycle` | Error | Theme `extends` forms a cycle. |
| `theme.token_cycle` | Error | Tokens refer to each other in a cycle. |
| `theme.bad_selector` | Error | A selector does not parse. The hint shows the grammar. |
| `theme.unknown_slot` | Error | A theme or selector names a slot the container kind does not define. |
| `theme.no_effect` | Warning | A container-scoped rule selects nothing inside that container. |
| `theme.unsafe_value` | Error | A style value could break out of its context (for example a URL or markup). |
| `erd.duplicate_column` | Error | Two column ids of a table or entity differ only by case. |
| `erd.unknown_column` | Error | A row or a references declaration names a column that does not exist. |
| `erd.bad_cardinality` | Error | A cardinality value is unknown, or an end has both a marker and a cardinality. |
| `marker.duplicate` | Warning | Two callouts carry the same marker label. |
| `marker.unmatched` | Warning | A marker has no note with its label, or a note has no marker to show where it belongs. |
| `svg.unsafe` | Error | A custom SVG holds something that is not allowed: a script, an event handler, a link outside itself, a filter, a dash pattern, text, or an element other than shapes, gradients, clip paths and styles. |
| `svg.no_bounds` | Error | A custom SVG has no viewBox, and no width and height. |
| `svg.too_large` | Error | A custom SVG has too many elements, nests too deeply or is too big on one side. |
| `meta.no_title` | Warning | The diagram has no `title`. |
| `meta.bad_source` | Error | `source` is not an absolute http(s) URL without credentials. |
| `limit.size` | Error | The document is larger than the size limit. |
| `limit.depth` | Error | Nesting is deeper than the depth limit. |
| `limit.elements` | Error | There are more elements than the element limit. |
| `limit.connectors` | Error | There are more connectors than the connector limit. |
| `limit.string` | Error | A string is longer than the string limit. |
| `limit.waypoints` | Error | A connector has more waypoints than the limit. |
| `limit.rules` | Error | A stylesheet layer has more rules than the limit. |
| `limit.extends_depth` | Error | Theme `extends` nesting is deeper than the limit. |
| `limit.svg` | Error | A custom SVG is larger than the limit. Reserved for the SVG feature. |
| `limit.ref_depth` | Error | A chain of relative references is longer than the limit. |
| `limit.work` | Error | The deterministic work budget was exhausted before validation finished. |
| `render.png_encode` | Error | The PNG encoder failed after the diagram was drawn. |
<!-- /boxscape:generated -->
