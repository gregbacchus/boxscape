---
name: boxscape-format
description: Write, validate, and canonicalize boxscape diagram files (*.boxscape.yaml). Use when creating or editing a diagram, theme, or example, or when interpreting boxscape diagnostics.
---

# Authoring boxscape diagrams

The authoring rules live in the skills boxscape ships, so there is one source. Read them with the tool itself:

```sh
boxscape skills list
boxscape skills show draw-diagram
boxscape skills examples "labeled connectors"
```

`draw-diagram` is the entry point and links to the specialists (flowcharts, swim lanes, architecture, connector routing, text fitting). Reference: `website/src/content/docs/format/` and `format/reference/` (generated). Schemas: `schemas/`. Examples: `examples/` (all executed by tests).

## Diagnostics

Validation returns every problem at once: stable `code`, `severity`, message, location and usually a `hint`. Fix all errors in one pass, then re-validate. Warnings do not make a document invalid. The shipped skills' Gotchas sections say how to avoid each common code. Code table: `format/reference/errors`.

## Canonicalize

There is one canonical text per diagram; example files and the diagrams in skills must already be canonical. In tests, `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test conformance` rewrites examples and expected files, and `BOXSCAPE_BLESS=1 cargo test -p boxscape-core --test skills_content bless` rewrites the diagrams in `skills/`. Review the diff before committing.

## When you change the format

Update, in the same change: the model and schema (`cargo xtask schemas`), the generated reference and skill regions (`cargo xtask docs`), at least one example per new property or value (`tests/doc_coverage.rs` enforces this), the guides, `README.md`, and **the affected shipped skills in `skills/`** (constitution Principle IX; the tests in `crates/boxscape-core/tests/skills_content.rs` fail on stale examples, unknown diagnostic codes and drifted generated regions). Then run `cd website && npm run build`.
