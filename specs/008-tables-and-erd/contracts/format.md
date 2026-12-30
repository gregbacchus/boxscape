# Contract: table, entity and cardinality syntax

## Table

```yaml
prices:
  type: table
  title: Price list          # optional caption row
  columns:                   # required, at least one; authored order
    item: Item               # shorthand: header text ("" = no header text)
    price:
      header: Price
      width: fit             # fit (default) | fill | positive length
      align: end             # start (default) | center | end
  rows:                      # authored order
    tea:
      item: Tea              # shorthand: cell text
      price:
        text: "4.00"
        badge: new           # optional pill beside the text
        class: [hot]
        style:
          text.color: "#b91c1c"
  row-styles:                # optional, by row id
    tea:
      class: [hot]
```

The header row is drawn when any column has non-empty header text.

## Entity

```yaml
users:
  type: entity
  title: users               # optional; default is the element id
  columns:                   # each column is a row
    id:
      type: uuid
      key: pk                # pk | fk | unique, or a list such as [pk, fk]
    email: text              # shorthand: type
    org_id:
      type: uuid
      key: fk
      nullable: true         # shown as "uuid?"
      references: orgs.id    # checked; draws nothing by itself
      class: [muted]
```

Row and column ids are unique within their element, not diagram-wide.

## Attachment

`id.rows.<row>[.left|.right|.center][@f]`; `id.cells.<row>.<column>[.anchor]` (tables and entities;
entity columns are rows, with cells `key`, `name`, `type`). A row end with no anchor takes the left or
right side facing the other end.

## Cardinality

```yaml
orders_user:
  from: users.rows.id
  to: orders.rows.user_id
  cardinality:
    from: exactly-one        # zero-or-one | exactly-one | zero-or-many | one-or-many
    to: zero-or-many
    notation: crowfoot       # crowfoot | uml; default from style `cardinality.notation`, else crowfoot
```

Crow's-foot sets the end marker of the same name (also usable in `ends`). UML draws `0..1`, `1`,
`0..*`, `1..*` beside the end. `ends.from` with `cardinality.from` (same for `to`) is
`erd.bad_cardinality`.

## Style parts

`table::header`, `table::row`, `table::cell`, `entity::header`, `entity::row`, `entity::cell`,
`entity::key` (selectors accept classes: `table.x::row`).

## Diagnostics

| Code | When |
|---|---|
| `erd.unknown_column` | a row or `references` names a column that does not exist |
| `erd.duplicate_column` | two column ids of one element differ only by case |
| `erd.bad_cardinality` | unknown cardinality value, or cardinality and `ends` on one end |
| `ref.unknown_row` | an attachment or `row-styles` names a missing row or column |
| `limit.elements` | rows and cells count toward the element limit |
