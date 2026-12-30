---
name: draw-erd
description: Draw entity relationship diagrams (ERD, database schema, data model) and plain tables with boxscape - entities with typed columns and keys, relationships attached to rows, crow's-foot or UML cardinality. Use when asked for an ERD, schema diagram, data model or a table in a diagram.
---

# Draw tables and entity diagrams

Read `draw-diagram` first for the workflow and format basics.

## The recipe

1. **One `entity` per database table.** `columns` is a mapping from column id to its type (`name: text`), or to a mapping when it needs `key` (`pk`, `fk`, `unique`, or a pair such as `[pk, fk]`), `nullable`, or `references: other.column`. The title is the id unless you set `title`.
2. **Connect rows, not boxes**: `from: customers.rows.id` to `to: orders.rows.customer_id`. A row is met on whichever side faces the other end.
3. **State cardinality** on the connector with `from` and `to`: `zero-or-one`, `exactly-one`, `zero-or-many`, `one-or-many`. It draws crow's-foot markers; `notation: uml` (or the style `cardinality.notation: uml`) writes `1`, `0..*` instead. Do not also set `ends` on that end.
4. **Order entities along the relationships**: parent on the left, child on the right, join tables between. The row lays them out and the gap grows to fit the markers, so set no positions.
5. **`references` is data only.** It is checked but draws nothing; add a connector to show the relationship.
6. **`table`** is for anything that is not a database: `columns` (header text, or `header`, `width`, `align`), `rows` keyed by id, `row-styles` to highlight a row, `badge` in a cell.

7. **Leave widths alone.** Entities and tables already share one width, line up their columns and wrap above 360. To tune, use styles: `max-width` on `entity`, `width.share: <group>` to size a set together, `wrap.priority`, `wrap.chars: "_"` (to wrap long names) or `column.width` on `entity.type::column` or `table.price::column`. Do not set `size` just to match widths.

A long schema does not read well as one row of boxes: group related entities in containers with `layout: {mode: grid}`, or draw several diagrams.

## Examples

| Need | Example |
|---|---|
| Two entities and one relationship | [two-entities](examples/two-entities.boxscape.yaml) |
| Many to many through a join table | [join-table](examples/join-table.boxscape.yaml) |
| A plain table with a badge and a highlighted row | [plain-table](examples/plain-table.boxscape.yaml) |

Search more with `boxscape skills examples "entity"`.

## Check before you finish

Render and look: every relationship starts and ends at the intended row, markers are clear of the entities, no connector runs through an entity.

## Gotchas

### Two columns that differ only by case

**Cite:** `erd.duplicate_column`. **Avoid:** give every column a distinct name; databases and `references` treat `id` and `ID` as the same. **Fix:** rename one.

```yaml expect=erd.duplicate_column
boxscape: "0.1"
title: Columns that differ only by case

elements:
  users:
    type: entity
    columns:
      id: uuid
      ID: int
```

```yaml
boxscape: "0.1"
title: Distinct column names

elements:
  users:
    type: entity
    columns:
      id: uuid
      legacy_id: int
```

### A reference to a column that is not there

**Cite:** `erd.unknown_column`. **Avoid:** copy the target column id exactly: `references: customers.id`. **Fix:** name a column that exists.

```yaml expect=erd.unknown_column
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.uid

connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```

```yaml
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.id

connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```

### A connector to a missing row

**Cite:** `ref.unknown_row`. **Avoid:** rows of an entity are addressed by column id, `entity.rows.column`. **Fix:** use an existing column id.

```yaml expect=ref.unknown_row
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.id

connectors:
  places:
    from: customers.rows.uid
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```

```yaml
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.id

connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```

### An invented cardinality word

**Cite:** `erd.bad_cardinality`. **Avoid:** use only the four values; there is no `one` or `many`. **Fix:** pick the matching one.

```yaml expect=erd.bad_cardinality
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.id

connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: many
```

```yaml
boxscape: "0.1"
title: Customers and orders

elements:
  customers:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      name: text
  orders:
    type: entity
    columns:
      id:
        type: uuid
        key: pk
      customer_id:
        type: uuid
        key: fk
        references: customers.id

connectors:
  places:
    from: customers.rows.id
    to: orders.rows.customer_id
    cardinality:
      from: exactly-one
      to: zero-or-many
```
