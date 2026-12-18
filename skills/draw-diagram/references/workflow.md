# The draw-validate-look-fix loop

## Write small, then grow

Start with the smallest diagram that shows the idea: a container with `layout`, a few boxes with `text`, and the connectors. Render it. Then add one thing at a time (a label, a class, a size) and render again, so the cause of any new problem is the last change.

## Render

```sh
boxscape render diagram.boxscape.yaml -o diagram.png
```

- Exit `0`: the PNG was written. Warnings may still be printed.
- Exit `3`: the diagram is invalid; no PNG. Exit `4` is an I/O problem and `5` a limit.
- Diagnostics are JSON on stderr: `{"diagnostics": [{"code", "severity", "message", "location", "hint"}]}`. Every problem is listed at once, so fix them all, then render again.

Over MCP, the `render_png` tool takes the YAML inline and returns the PNG, dimensions and diagnostics.

## Read a diagnostic

- `code` is stable. Group names tell you where to look: `syntax.*` (YAML text), `schema.*` (property names and values), `ref.*` (unknown ids, anchors, classes), `value.*` and `layout.*` (sizes and positions), `route.*` and `anchor.*` (connectors), `text.*`, `limit.*`.
- `location` gives the line, column and element id.
- `hint` says how to fix it: usually a nearest-name suggestion or the list of valid values. Use it.
- The specialist skills' Gotchas explain how to avoid each common code in the first place. The full code table is in [format-primer.md](format-primer.md).

## Look at the picture

Open the PNG and check, in this order:

1. Is everything visible and inside its container?
2. Is any text clipped or touching an edge?
3. Does any connector run through a box, or two connectors run on top of each other?
4. Do labels and arrowheads have clear space?
5. Do rows and columns line up? Is spacing even?
6. Does the diagram read in one direction?

Some problems raise no diagnostic: boxes slightly off a grid, a side branch overlapping its decision, labels too long to read. Looking is part of the job.

## Canonical form

boxscape has one canonical text per diagram: connectors sorted by id, properties in a fixed order, defaults omitted, comments kept. Write it that way from the start: block style, 2-space indent, no defaults restated.
