# Contract: Embedded Output Metadata

Implements FR-007a, FR-007b, FR-009a. The format defines the fields and their meaning; renderers (a later feature) perform the embedding.

## Fields

| Field | Source | Meaning |
|---|---|---|
| `boxscape:version` | header `boxscape` | Format version of the source document |
| `boxscape:title` | header `title` | Diagram title |
| `boxscape:description` | header `description` | Accessible description |
| `boxscape:source` | header `source` | Absolute http(s) URL of the source document |
| `boxscape:generator` | the rendering tool | Tool name and version (set by the renderer, not by the document) |

## Mapping by output format (expected; confirmed by the renderer feature)

| Output | Where |
|---|---|
| SVG | `<title>` and `<desc>` on the root; `<metadata>` with the fields above in an `boxscape:` XML namespace; element descriptions as child `<title>`/`<desc>` and `aria-*` where applicable |
| PNG | `tEXt`/`iTXt` chunks keyed `Title`, `Description`, `Source`, and `boxscape:*` for the rest |
| PDF | Document info (`Title`, `Subject` = description) and an XMP packet |

## Rules

- All text is **escaped** for the target format; markup-like text is never interpreted (INV-S3).
- `source` is emitted only if it passed validation (`meta.bad_source`); URLs with credentials or non-http(s) schemes are never embedded.
- Whether the **full source document** may additionally be embedded (e.g. compressed in SVG metadata) is a renderer-feature decision, noted here as an open item; the format guarantees only the fields above.
