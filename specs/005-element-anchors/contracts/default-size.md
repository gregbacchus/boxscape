# Contract: Default Box Size and Color

Implements FR-009 to FR-016, FR-018.

## D1. Rule

For an element of type `box` with no `size` property, the width is the token `size.box.width` and the height is `size.box.height` of the effective token table (theme stack, then the diagram's `tokens:`). A number is a fixed length in diagram units; `fit` is the natural size. If a token is absent (a custom theme cannot remove the base, so this does not happen in practice), the rule is `fit`.

If `size` is written, each entry of the pair is authoritative on its axis: `fit`, `auto` and `fill` mean what they mean in L2, a number is fixed. `size` always has two entries, so there is no one-axis override.

Containers and `text` elements do not read the tokens; their default is `fit` on both axes.

## D2. Alignment `stretch`

`align: stretch` stretches children whose cross size is `fill` or *unset*. A default (theme-supplied) size is unset: the author did not fix it, so stretch still applies.

## D3. Text

A fixed default width wraps text at `width − horizontal padding` (existing T-rules). Height `fit` includes wrapped lines. A box with no text resolves to the default width and padding-only height.

## D4. Tokens

See data-model: `size.box.width` (`160`, compact `120`) and `size.box.height` (`fit`).

A `size` entry written as `$size.box.height` (a token reference) follows the token's value: a number is fixed, `fit` is `fit`.

## D5. Color

Default theme `box` rule: `fill: $color.fill.blue`, `text.color: $color.ink.blue`. Contrast ≥ 4.5:1 (existing contrast test, extended to the box default under default, `vivid`, `night`).

`max-width` caps only a `fit` width. With a fixed default width the text wraps at the box width minus padding, and `max-width` has no effect on the box (it still limits wrapping if smaller than that).

## D6. Diamond text area

For `shape: diamond` the text area is the inscribed rectangle: `width / 2` by `height / 2`, with padding taken inside it. So:

- `fit` width = `2 × (text width + horizontal padding)`; `fit` height = `2 × (text height + vertical padding)`;
- with a fixed width, text wraps at `width / 2 − horizontal padding`, and `max-width` is halved the same way;
- `layout.text_overflow` compares the text height with `height / 2 − vertical padding`.

Other shapes are unchanged.

## D7. Boxes on a tinted container

The base theme adds, for each color class `H`:

- `.H box` sets `fill: $color.canvas` and `text.color: $color.text`, so an unclassed box on a container with class `H` (at any depth) is a surface-colored card;
- `container box.H` sets that class's own fill and ink again, so a box that names a color class wins over the rule above.

Boxes in unclassed containers, and boxes outside containers, are unchanged (blue). The pairs are already covered by the contrast test (`color.text` on `color.canvas`).
