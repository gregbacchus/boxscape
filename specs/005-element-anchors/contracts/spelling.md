# Contract: en-US Spelling

Implements FR-028 to FR-032.

## S1. Renames

| Old | New | Where |
|---|---|---|
| `centre` | `center` | `align`/`justify`/`text.align` values, connector anchor name, docs |
| `colour` | `color` | token namespace (`color.*`), style property (`text.color`), prose |
| `grey` | `gray` | token names (`color.fill.gray`), built-in class `.gray`, prose |
| `behaviour`, `neighbour`, `-ise/-isation` words | `behavior`, `neighbor`, `-ize/-ization` | prose, comments, identifiers |

The authoritative old-word table is `OLD_SPELLINGS` in `crates/boxscape-core/src/diag.rs`; the guard test reads the same table.

## S2. Diagnostics

An unknown enum value, property, token namespace, token name or class equal to an old spelling (or containing one as a dotted segment) yields the usual error plus a hint that starts "Spelling is en-US: use '<new>'." No alias is accepted.

## S3. Guard

`tests/spelling.rs` fails when an old word appears (word-boundary, case-insensitive) in `schemas/`, `crates/boxscape-core/src/theme/builtin/`, `examples/` (except files listed in `examples/errors/spelling-allow.txt`), `website/src/content/`, `README.md`, `AGENTS.md`, `.agents/skills/`, `specs/` and Rust sources. A short allow-list covers the spelling table itself and the migration note's rename table.
