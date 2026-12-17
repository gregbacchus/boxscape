# Research: Box Text Zones and Badges

Decisions made while planning; each lists rationale and the alternatives rejected.

## R1. One `Part` value for zones and badges

**Decision**: A zone and a badge share one value type, `Part { text, class, style }`, held in an ordered map from `Position` to `Part`. `Body::Box` becomes `{ shape, text: Option<PartMap>, badge: Option<PartMap> }`. A plain string is the map with a single `center` (text) or `top-right` (badge) part with no class or style.

**Rationale**: The spec gives both the same value forms (FR-001, FR-006, FR-009, FR-025) and the same position names, so one parser, one validator and one canonicalizer serve both. Reading order (R3) is a property of the map type.

**Alternatives**: separate `Zone` and `Badge` types (twice the code, drift risk); keeping `text: Option<String>` and adding `zones` (two sources of truth for the center text).

## R2. Plain string versus map in the canonical form

**Decision**: The canonical form writes `text: Foo` when the map is exactly one `center` part with no class and no style, and `badge: "3"` when it is exactly one `top-right` part with no class and no style; otherwise a map in reading order, each value a string when it has no class or style, else a mapping with keys in the order `text`, `class`, `style`. Parsing accepts every form.

**Rationale**: FR-004 and INV-M1: one canonical text, lossless re-parse. Strings stay the common case.

**Alternatives**: keep the written form (two texts for one document); always write maps (breaks every existing document's canonical form).

## R3. Reading order everywhere

**Decision**: `Position::ALL` is `top-left, top, top-right, left, center, right, bottom-left, bottom, bottom-right`. The map, canonical output, `texts` and `badges` geometry (a `BTreeMap` keyed by the position name sorts alphabetically, so the geometry maps use a fixed ordering key, see R9), painting order and the overlap check all use it.

**Rationale**: Owner decision in clarify; determinism (INV-D1).

## R4. Styling parts through the slot selector

**Decision**: Add `badge` and `zone` to `selector::SLOTS`. A part is matched as a subject of the owning element's type (`box`) with the part's own classes (explicit classes plus `shape-<shape>`) and the slot `badge` or `zone`. The existing matching rule (a compound with `::slot` matches only a subject of that slot, and an unslotted compound only an unslotted subject) keeps `box` rules off parts, so a badge does not inherit the box's fill and radius. The built-in theme therefore defines explicit rules: `box::badge` (the look), `.<hue>::badge` for the seven hues, and `.muted`, `.muted::zone`, `.muted::badge`, `.small`, `.small::zone`, `.small::badge`.

**Effective style of a part**: start from the box's effective style restricted to inherited properties (font, text color, line height, opacity), then rules in the usual layers L1 to L3 that match the part subject, then the part's `style` (L4). A zone therefore looks like the box's own text unless a class or style changes it (FR-025).

**Rationale**: reuses the cascade with no new matching semantics, and a theme can restyle badges and zones (FR-010). The explicit per-slot class rules keep the existing "slot rules match only their slot" behavior unchanged for any other caller.

**Alternatives**: new `badge.*` style properties (duplicates `fill`, `padding`, `radius`; the first draft of the spec); a synthetic `text` element per part (the `text` type rules reset the box's font size and color, breaking "zone looks like the box's text"); letting class-only rules match every slot (changes existing semantics).

## R5. Allowed zone style properties

**Decision**: A zone's `style` accepts `font.family`, `font.size`, `font.weight`, `line.height`, `text.color`, `opacity` (FR-025; the box's `text.align` governs lines inside a wrapped zone, FR-017). Any other property is `schema.unsupported_property`. A badge's `style` accepts those plus `fill`, `stroke`, `stroke.width`, `radius`, `padding`.

**Rationale**: FR-025 and FR-009; the check is a table lookup.

## R6. Position arithmetic for badges

**Decision**: A badge is centered on `anchors::anchor(shape, rect, radius, position)`. That function already returns the 45-degree arc point for a `rounded` corner (`radius - radius/sqrt(2)` in from each side) and the corner itself for a rectangle, matching FR-008, so no new geometry is needed. The pill is `w x h` from text width plus horizontal padding and text height plus vertical padding; its origin is `point - (w/2, h/2)` using the same half-rounding as element anchors (`rdiv`, half away from zero).

**Valid positions** (FR-007): `rectangle`, `rounded`: eight outline positions. `diamond`, `ellipse`, `cylinder`, `cylinder-horizontal`: `top`, `right`, `bottom`, `left` (the cylinders' corner anchors are bounding-box corners, off the outline).

## R7. Badges are outside layout and inside the canvas

**Decision**: Badge rectangles are computed after element geometry (they depend on the box's final rectangle and radius) and published in `ElementGeometry.badges`. The canvas bounds computation adds every badge rectangle. Flow, stack and grid never see badges. `clip` on an ancestor clips a badge like any drawn part of the box (spec edge case).

**Rationale**: FR-012, FR-013; equal boxes with and without a badge resolve identically (SC-002).

## R8. Connector end at a badge

**Decision**: After a connector end's attachment point is computed, if it lies inside a badge rectangle of that element, the end moves along its approach direction (the side's outward normal for a side attachment; the dominant axis toward the other end for a fixed anchor, as for existing fixed ends) from the anchor point to the first point on the badge outline. The `Attachment` published keeps the box's anchor name and fraction (FR-016); the route's end point and marker move. Badge rectangles are added to the obstacle list under their element for `route.crosses_element` (FR-016a); ends attached to that element and its ancestors are exempt through the existing skip set.

**Alternatives**: attach to the badge as a new anchor (changes the published anchors and the format of `from`/`to`); shorten by a fixed gap (a pill is not square).

## R9. Geometry output ordering

**Decision**: `texts` and `badges` are `BTreeMap<String, _>` keyed by the position name in the geometry JSON. Their serialization order is alphabetical, which is deterministic; consumers read by key. The reading order of R3 is used for painting, canonical YAML and the overlap check, not for JSON key order.

**Rationale**: byte-identical output needs a fixed order, not a visually meaningful one; every other geometry map in the result is alphabetical already.

## R10. Zone layout model

**Decision**: Zones are laid out as three horizontal tracks per row (left, center, right) and three rows (top, middle, bottom). Full rules are in `contracts/text-zones.md`. The existing single `node.text` becomes the `center` zone, so every existing code path (diamond half-area, cylinder cap shift, overflow check, `text_content`) still sees one center text unchanged; additional zones are placed inside the same text content rectangle.

**Rationale**: SC-005 (byte-identical output for plain strings) and the diamond and cylinder rules stay valid.

## R11. Paint order

**Decision**: `draw` paints elements, then connectors, then badges (FR-014a). Badges use the box's drawn rectangle for their position, so a badge drawn above a clipped ancestor still obeys its clip.

## R12. New diagnostic codes

**Decision**: `schema.unsupported_position` (error: a position the shape does not accept, listing the valid ones), `schema.unsupported_property` (error: a style property a zone or badge does not accept, listing the allowed ones), `layout.badge_overlap` (warning). The invalid position key (not one of the nine) uses `schema.bad_enum` with the nine names in the hint and a note that `start`/`end` belong to `anchor`. Empty map, empty string, a newline in a badge: `schema.bad_value`. `route.crosses_element` is reused.

## R13. Built-in `small` size

**Decision**: `small` sets `font.size: $font.sm` (12, one step below `$font.md` 14), and `compact`/`vivid`/`night` inherit it. `radius.pill` is 999 (the outline clamps a radius to half the short side).
