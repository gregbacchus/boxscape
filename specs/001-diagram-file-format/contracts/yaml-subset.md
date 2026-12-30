# Contract: YAML Subset and Canonical Form

Implements FR-001, FR-001a, FR-001b, FR-002, FR-003, FR-005, FR-040. A document is valid only if it is both inside this subset and valid against the model.

## Accepted syntax

- Encoding UTF-8, no BOM (a BOM is stripped with warning `syntax.bom`); LF line endings (CRLF accepted on input with warning `syntax.crlf`, normalized on output); final newline required in canonical form.
- **Block style only**: block mappings (`key: value`), block sequences (`- item`). Indentation is **2 spaces**; tabs for indentation → `syntax.tab`.
- Scalars: plain, single-quoted, double-quoted. Multi-line strings only as block scalars `|` (literal, keep line breaks) — folded `>` is rejected.
- Comments: `# …` on their own line or after a value (preceded by ≥ 1 space).
- Single document; one optional leading `---` is accepted and dropped from canonical output.

## Rejected syntax (each is a located error)

| Construct | Code |
|---|---|
| Anchors `&a`, aliases `*a`, merge keys `<<` | `yaml.anchor`, `yaml.alias`, `yaml.merge` |
| Tags `!tag`, `!!str` | `yaml.tag` |
| Flow collections `{}` `[]` (except the empty `[]`/`{}`; and short coordinate pairs, see below) | `yaml.flow` |
| Multiple documents, directives (`%YAML`) | `yaml.multidoc`, `yaml.directive` |
| Duplicate keys in a mapping | `yaml.duplicate_key` |
| Complex keys (`? `), non-string keys | `yaml.complex_key` |
| Folded block scalar `>` | `yaml.folded` |
| Nesting deeper than the limit, oversize input | `limit.depth`, `limit.size` |

**Short flow pairs**: to keep coordinate pairs on one line (diff-friendly), a flow sequence of **2 to 4 scalars with no nested collections** is accepted and is the canonical spelling for `at`, `size`, `margin` quad values, and waypoints: `at: [120, 40]`. All other flow use is rejected.

## No implicit typing

The parser never infers types from scalars. A scalar is a string until the **schema** says otherwise: numbers are parsed only where the model expects a number; booleans only where the model expects a bool (`true`/`false` lowercase only). Strings that could read as another YAML type (`yes`, `no`, `on`, `off`, `null`, `~`, `1e3`, `0777`, `0x1F`, `.5`, values starting with a special character, or containing `: ` or ` #`) are **always double-quoted by the canonical writer**, so the output is unambiguous under any YAML 1.1/1.2 reader. The single letters `y` and `n` are left plain (only a strict YAML 1.1 reader treats them as booleans, and ids such as `x`/`y` are common); the oracle test pins this decision. The conformance suite proves this using an independent full-YAML parser as an oracle (dev-only).

## Canonical form (the single byte sequence, FR-001)

1. 2-space indentation, `\n` endings, exactly one final newline, no trailing spaces, no blank lines inside a mapping block; **one blank line between top-level sections** only.
2. **Mappings keyed by id** (`connectors`) are sorted ascending by id (bytewise UTF-8). `elements`, `children`, and table and entity `columns`, `rows` and `row-styles` keep their authored order (amended by 005-element-anchors, FR-044: the order is the auto-layout order); a document that only reorders them is a different document.
3. **Property order** within an object is the model's declared field order (see data-model.md); absent optional properties are omitted; defaults are omitted (a property equal to its default is not written).
4. `class` lists are sorted ascending and de-duplicated. `labels` are sorted by (`at`, `text`). Lists whose order is **semantic** keep their authored order and are documented as order-significant: `theme` (extends order), `rules` and `styles` (source order is the cascade tie-break, FR-019), `via` (waypoints). All other lists have a defined canonical order.
5. Numbers: shortest decimal (no trailing zeros, no `+`, no leading zeros, `-0` → `0`), ≤ 3 decimals.
6. Strings: plain when safe; otherwise double-quoted with `\"`, `\\`, `\n`, `\t`, `\uXXXX` escapes; long text stays on one line unless it contains newlines, in which case a literal block scalar `|` is used. **No line wrapping** by the writer (avoids reflow churn, FR-005).
7. Comments: a comment is attached to the **next** node (full-line comment) or to the node on the same line (trailing). It is re-emitted in the same relative position under its node. Comments with no surviving node (node deleted) are dropped; comment text is never altered. Comments never affect meaning.
8. Paint order and flow order are the explicit `z` / `order` properties, never document order (research R7).

## Edit-locality guarantee (FR-002, FR-005)

For any single-property change to one element, the canonical text differs in only that property's line(s) (a changed value) plus, for insertion or deletion of an element, one contiguous block of lines positioned by id order. No other line changes. Property-based tests assert this on randomly generated documents (SC-001).

## Version and forward compatibility (FR-006)

Header `boxscape: "MAJOR.MINOR"`. Unsupported MAJOR → `version.unsupported` and no further interpretation. A newer MINOR is interpreted with unknown properties ignored and reported as warning `version.unknown_property`; same-minor unknown properties are errors `schema.unknown_property`.

## Round-trip law (FR-040, INV-M1)

For every valid document `d`: `parse(canonical(parse(d)))` equals `parse(d)` (model equality), and `canonical(parse(canonical(x))) == canonical(x)`.
