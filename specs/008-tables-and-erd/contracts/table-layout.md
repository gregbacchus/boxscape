# Contract: table and entity layout

A table or entity is laid out as one grid; it is a leaf element.

- **T1 Columns.** A fixed column has its width. A fit column is as wide as its widest header or body cell,
  text unwrapped. A fill column behaves as fit unless the table has a fixed width; then the fill columns
  share what the other columns leave equally (odd thousandths go to the earlier ones).
- **T2 Width.** The natural width is the sum of the columns, or the title's width when that is larger; the
  difference goes to the last column. A table made wider than its content gives the extra to the last column.
- **T3 Wrapping.** Text wraps in fixed columns, and in fill columns of a fixed-width table.
- **T4 Rows.** A row is as tall as its tallest cell. A cell is its text plus padding; a badge is a pill
  after the text, separated by the cell's left padding.
- **T5 Stacking.** Title, header (only when some column has header text), then rows, top to bottom. A table
  made taller than its content gives the extra to the last row.
- **T6 Entities.** Columns are `key`, `name`, `type`; `key` is omitted when no column has a key. A
  nullable type is shown with `?`. The title is `title`, else the id.
- **T7 Attachment.** `rows.<row>` is the row rectangle; with no anchor it is met on its left or right,
  whichever faces the other end. `cells.<row>.<column>` is the cell rectangle.
- **T8 Cardinality.** Crow's-foot draws the marker of the same name. UML draws the multiplicity beside the
  end, 3 units out from the element and above the line (below it on a bottom side), and no marker.
