# Layout and sizing audit (after the Phase 9 work)

Method: rendered the common scenarios with the current defaults and read the model for consistency.
Scenarios: unplaced boxes with connectors at the root (A), a container with a title and three boxes (B),
nested containers (C), flowed plus pinned boxes (D), long text (E), `fill` in a column (F), grid (G),
row of unequal heights (I), plus probes P1 to P5.

## Defects (behavior that is wrong or surprising)

| # | Finding | Evidence | Severity |
|---|---|---|---|
| D1 | **Flow order is alphabetical by id**, not authored order. Children and elements are `BTreeMap`s; flow sorts by `(order, id)`. Scenario A authored `web, api, db`, laid out `api, db, web`, so `web -> api` crosses `db`. | A, B | High: breaks the basic expectation of an auto-layout |
| D2 | **Root gap is 0** while a container's gap is 28 (theme `container` rule). Unplaced boxes at the root touch. | A, D, E | High: most common case looks broken |
| D3 | **`size: [fill, fit]` container inside a column/row cycles** (`layout.cycle`): a filled axis is read from the parent's arrangement while the arrangement asks for the child's fitted other axis. | P5 | High: very common (full-width card in a column) |
| D4 | **Fixed width + fit height container cycled** in any flow parent (the container's own fixed width was read from the parent's plan). Fixed in this change with a regression test. | P4 | Fixed |
| D5 | The root never wraps under `canvas.size: auto` (no definite width), so many unplaced elements make one very long row. | read | Medium |
| D6 | Cycle messages name the root as `''`; percent inside a fit container is a cycle with the generic hint. | P2, P4 | Medium (diagnostics quality) |
| D7 | `anchor` on an in-flow child is silently ignored. | P3 | Low (documented, but easy to miss) |

## Consistency review

| Concept | Rule today | Verdict |
|---|---|---|
| `at` + `anchor` | `at` places the anchor point, default center; ignored for in-flow children. | Consistent. Containers also default to center, as decided. |
| Size defaults | box `[160, fit]` (theme tokens), container and text `[fit, fit]`. `auto` is `fit`. | Consistent; `auto` is a redundant spelling of `fit`. |
| Layout default | flow row; `at` children leave the flow; `none` explicit. Root treated as a container. | Right idea; D1, D2, D5 make it not yet "work as expected". |
| Gap | `layout.gap`, else style `gap` (container rule 28), else 0. Root has no style. | Inconsistent (D2). |
| Panning | `fit` axes wrap tight bounds; fixed axes keep origin. | Consistent. |
| Connector room | per pair, stack/flow only, facing sides. | Consistent; not applied in `grid` or across container boundaries (documented). |
| Percent / `fill` | need a definite parent; cycle in `fit` parents and the auto root. | Correct but D3 and D6 hurt. |
| Alignment | `align` default `start`, `justify` default `start`, `stretch` only for unset sizes. | Consistent. |

## Recommendations

1. **D1**: keep authored order. The canonical form must then preserve element order instead of sorting by id
   (a constitution/invariant change, INV-M1 canonical form), or flow could default `order` from the authored
   position. Preserving order also gives the minimal-diff behavior you asked for.
2. **D2**: the root takes `gap` (and any other layout property) from the theme's `container` rule, like a
   container with no visual style.
3. **D3**: resolve the filled axis first, then the fitted axis (two-step plan), or document and diagnose it.
4. **D5**: a default wrap width for the auto canvas (a `size.canvas.wrap` token) or default the root to a column.
5. **D6**: name the root "the diagram" in messages and give percent-in-fit its own hint.

## Status

D1 (FR-044), D2 (FR-045), D3 (FR-046) and D6 (FR-047) are implemented with tests (`authored_order.rs`, `geom_layout_cycles.rs`). D4 was fixed earlier. D5 is accepted as is (owner decision). D7 is unchanged.
