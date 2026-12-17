# Hand derivations

Each fixture's expected `*.geometry.json` was derived from the contracts by the arithmetic below (YAML comments cannot live in the fixtures: examples must be in canonical form, which has no comments).

## connector-straight

Hand derivation (contracts/anchors.md A4, contracts/routes.md R1): a is 40 x 40 at (0, 0), b is 40 x 40 at (100, 0).
The other end lies to the right, so a exits on its right side and b is entered on its left side.
One end per side -> fraction 0.5: a.right = (40, 20), b.left = (100, 20). Same y, so one straight segment.

## fill-remainder

Hand derivation (contracts/layout.md L5): content width 100, three fill children, no gap.
100 / 3 = 33.333...; the remainder 0.001 goes to the first child (largest remainder, earliest first):
widths 33.334, 33.333, 33.333; x positions 0, 33.334, 66.667.

## grid

Hand derivation (contracts/layout.md L4): grid with 2 columns, gap 5, four 30 x 20 items.
Column width = max item width = 30, row height = 20. Cells at (0, 0), (35, 0), (0, 25), (35, 25).

## jump-crossing

Hand derivation (contracts/jumps.md J1): four 20 x 20 boxes. h runs l.right@0.5 = (20, 50) to r.left@0.5 = (180, 50).
v runs t.bottom@0.5 = (100, 20) to m.top@0.5 = (100, 100). They cross at (100, 50), strictly inside both segments.
Neither requests a hop, so the horizontal connector (h) hops. jump.size defaults to 6, so the span is 100 +- 3 = [97, 103].

## stack-column

Hand derivation (contracts/layout.md L4): same container as stack-row but direction column.
a at (0, 0); b at (0, 20 + 5) = (0, 25). Diagram space: b = (10, 35).

## stack-row

Hand derivation (contracts/layout.md L4): container c is 220 x 120 with padding 10, so the content box
is 200 x 100 at (10, 10). Stack row, gap 5: a (30 x 20) at x 0; b (40 x 10) at x 0 + 30 + 5 = 35, y 0.
b in diagram space: (10 + 35, 10 + 0) = (45, 10). Canvas is the union of the boxes plus the 16 margin.

## text-measure

Hand derivation (contracts/text.md): font mono, size 10 -> 6 units per glyph, line height 12.5.
  hello  "Hello"   5 glyphs -> text block 30 x 12.5
  centred  box 100 x 40 at (0, 30), text "AB" -> 12 x 12.5, centred: x = (100 - 12) / 2 = 44, y = 30 + (40 - 12.5) / 2 = 43.75

## connector-elbow

a (40 x 40 at the origin) is left with `a.right`, a fixed side at fraction 0.5: (40, 20). b is 40 x 40 at (100, 100); `b.top` at 0.5 is (120, 100).
Exiting right and entering a top side that lies below and to the right gives one bend (routes.md R1): right to x = 120, then down. Path (40,20) -> (120,20) -> (120,100).

## connector-label

Straight path (40,20) -> (100,20), length 60. A label at fraction 0.5 sits at (70, 20). Text "Hi" in mono 10 is 2 x 6 = 12 wide, 12.5 high.
Centred on the point: x = 70 - 6 = 64, y = 20 - 6.25 = 13.75.

## connector-arrow

Straight path as in connector-label, ending in an `arrow` marker of the default size 8 (markers.md M3, M4). The tip is the end point (100, 20);
the base is 8 back along the path at (92, 20); the barbs are +-4 across: (92, 16) and (92, 24).

## edge-empty-fit

A fit container with no children and no padding is 0 x 0 (layout.md L2), as is a box declared `[0, 0]`. c is at (10, 10), z at (50, 10).
The canvas is the union of the boxes, x 10..50 and y 10..10, grown by the 16 margin: x = -6, y = -6, w = 40 + 32 = 72, h = 0 + 32 = 32.

## edge-cross-container

p (padding 10) holds a at (0, 0): diagram (10, 10), 20 x 20. q at (200, 0), padding 10 holds b: diagram (210, 10). The nearest common proper ancestor is the root, so the path is in
diagram space. a is entered on its right side at fraction 0.5 (30, 20); b on its left side (210, 20). One straight segment (30, 20) -> (210, 20). Canvas: x 0..300, y 0..100, plus 16 each side = 332 x 132.

## edge-short-final-segment

a is 100 x 60 at the origin and b is 100 x 60 at (105, 0): the gap is 5. `a.right` is (100, 30) and `b.left` (105, 30), a final segment of length 5.
The default `arrow` marker is 8 long, so `route.marker_clearance` is a warning (markers.md M5); the marker is still drawn: tip (105, 30), base (97, 30), barbs (97, 26) and (97, 34).
