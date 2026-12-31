# Contract: Diagnostics and Error Codes

Implements FR-038, FR-039, INV-C2, INV-I4. Codes are **stable**: never reused, never renamed (a rename = new code + old code retired in the changelog).

## Diagnostic shape (JSON)

**Report envelope** (INV-C3): every serialized validation result is `{ "schema_version": "1", "diagnostics": [ … ] }`; fields are only added in minor versions of this report schema.

```json
{
  "code": "ref.unknown_element",
  "severity": "error",
  "message": "Connector 'c1' targets unknown element 'webb'.",
  "hint": "Did you mean 'web'?",
  "location": { "path": "connectors.c1.to", "id": "c1", "line": 42, "column": 11, "length": 4 },
  "related": [{ "path": "elements.web", "line": 7 }]
}
```

- `severity`: `error` (document invalid), `warning` (valid, suspect), `info`.
- `location.path` is the document property path; `line`/`column` are 1-based UTF-8 character positions when the diagnostic came from text.
- Validation returns **all** diagnostics in one pass, ordered by (line, path, code) for determinism (INV-I4, INV-D1).
- `hint` is present whenever a likely fix exists (nearest name by edit distance ≤ 2, valid alternatives, etc.).

## Catalog (v0.1)

| Group | Codes |
|---|---|
| `syntax.*` | `syntax.tab`, `syntax.bom` (w), `syntax.crlf` (w), `syntax.indent`, `syntax.unterminated_string`, `syntax.bad_escape`, `syntax.encoding` |
| `yaml.*` | `yaml.anchor`, `yaml.alias`, `yaml.merge`, `yaml.tag`, `yaml.flow`, `yaml.multidoc`, `yaml.directive`, `yaml.duplicate_key`, `yaml.complex_key`, `yaml.folded` |
| `schema.*` | `schema.unknown_property`, `schema.missing_property`, `schema.wrong_type`, `schema.bad_enum`, `schema.bad_value`, `schema.unsupported_position`, `schema.unsupported_property` |
| `version.*` | `version.missing`, `version.unsupported`, `version.unknown_property` (w) |
| `id.*` | `id.invalid`, `id.duplicate` |
| `ref.*` | `ref.unknown_element`, `ref.unknown_slot`, `ref.unknown_row`, `ref.unknown_anchor`, `ref.unknown_class` (w), `ref.unknown_token`, `ref.unknown_theme`, `ref.retired_theme`, `ref.unknown_icon`, `ref.unknown_participant`, `ref.unresolved_external` |
| `icon.*` | `icon.pack_not_installed` |
| `value.*` | `value.bad_form`, `value.cycle`, `value.unresolvable`, `value.axis`, `number.precision`, `number.range` |
| `anchor.*` | `anchor.fraction_range`, `anchor.empty_slot`, `anchor.name_collision`, `anchor.coincident` (w) |
| `layout.*` | `layout.cycle`, `layout.overflow` (w), `layout.text_overflow` (w), `layout.badge_overlap` (w), `layout.callout_overlap` (w), `layout.callout_no_space` (w) |
| `slot.*` | `slot.unknown` |
| `route.*` | `route.overlap` (w), `route.crosses_element` (w), `route.bad_segment`, `route.marker_clearance` (w) |
| `resolve.*` | `resolve.overflow` |
| `text.*` | `text.font_substituted` (w) |
| `theme.*` | `theme.cycle`, `theme.token_cycle`, `theme.bad_selector`, `theme.unknown_slot`, `theme.unsafe_value`, `theme.no_effect` (w) |
| `erd.*` | `erd.duplicate_column`, `erd.unknown_column`, `erd.bad_cardinality` |
| `marker.*` | `marker.duplicate` (w), `marker.unmatched` (w) |
| `sequence.*` | `sequence.not_active`, `sequence.lifetime`, `sequence.reply_without_call` (w) |
| `svg.*` | `svg.unsafe`, `svg.no_bounds`, `svg.too_large` |
| `meta.*` | `meta.no_title` (w), `meta.bad_source` |
| `limit.*` | `limit.size`, `limit.depth`, `limit.elements`, `limit.connectors`, `limit.string`, `limit.waypoints`, `limit.rules`, `limit.extends_depth`, `limit.svg`, `limit.ref_depth`, `limit.work` |
| `render.*` | `render.png_encode` |

(w) = warning by default. `limit.work` is raised when the deterministic work budget (a count of lexer, parser, and validator operations that stands in for wall time, because the pure core has no clock) is exhausted; wall-clock timeouts are enforced by the frontends. `ref.unknown_class`: a class with no matching rule in the effective theme is a **warning** only (themes may legitimately omit styling); a class used in a selector but never applied is not diagnosed. `theme.no_effect`: a container-scoped rule whose selector cannot match anything inside that container.

## Exit-code mapping (informational, used by the later CLI feature, INV-C4)

`limit.*` → 5; any other `error` → 3; none → 0 (warnings do not change the exit code).
