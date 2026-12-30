# Contract: table and entity layout

A table or entity is laid out as one grid; it is a leaf element.

- **T1 Columns.** A fixed column has its width. A fit column is as wide as its widest header or body cell,
  text unwrapped. A fill column behaves as fit unless the table has a fixed width; then the fill columns
  share what the other columns leave equally (odd thousandths go to the earlier ones).
- **T2 Width.** The natural width is the sum of the columns, or the title's width when that is larger; the
  difference goes to the last column (see T8, T9). A table made wider than its content gives the extra to the last column.
- **T3 Wrapping.** Text wraps in fixed columns, and in fill columns of a fixed-width table.
- **T4 Rows.** A row is as tall as its tallest cell. A cell is its text plus padding; a badge is a pill
  after the text, separated by the cell's left padding.
- **T5 Stacking.** Title, header (only when some column has header text), then rows, top to bottom. A table
  made taller than its content gives the extra to the last row.
- **T6 Entities.** Columns are `key`, `name`, `type`; `key` is omitted when no column has a key. A
  nullable type is shown with `?`. The title is `title`, else the id.
- **T7 Attachment.** `rows.<row>` is the row rectangle; with no anchor it is met on its left or right,
  whichever faces the other end. `cells.<row>.<column>` is the cell rectangle.
- **T8 Shared widths.** Elements with no `size` and the same `width.share` value (default `entities`
  for entities and `tables` for tables; `none` opts out) take the width of the widest, and their entities share `key`, `name` and `type` column widths
  (a `key` column appears in all when any has a key).
- **T9 Maximum width.** `max-width` (element property, else the style, default `$size.table.max-width` = 360)
  narrows columns tier by tier in ascending `wrap.priority`, widest first; `none` and fixed columns never
  wrap, and lines break at spaces, hyphens
  and the column's `wrap.chars`, and no column goes below its longest unbreakable word (the table may then exceed the maximum).
  Defaults: entity `type` 1, `name` 2, `key` none; table `fill` 1, `fit` 2.
- **T10 Column styles.** `::column` selects a column by its id or entity role (`table.price::column`,
  `entity.type::column`): `column.width`, `text.align`, `wrap.priority`, `wrap.chars`, `min-width`, `max-width`. A
  column's own `width` and `align` win.
- **T12 Entity defaults.** Entity cells are classed `key`, `name` or `type`, plus `pk`, `fk`, `unique` and
  `nullable`. The default theme sets types small and muted, primary key names bold and nullable
  names muted. Tables have none of this.
- **T11 Cardinality.** Crow's-foot draws the marker of the same name. UML draws the multiplicity beside the
  end, 3 units out from the element and above the line (below it on a bottom side), and no marker.
