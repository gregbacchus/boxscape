# Analysis Report (pass 2): spec 005

Re-run over the artifacts after the pass-1 fixes and the third clarification pass.

| ID | Sev | Finding | Resolution |
|---|---|---|---|
| B1 | M | Relative references inside fit containers were an over-broad restriction (broke the common sibling pattern, e.g. `nested-cards`) | Narrowed: sibling and descendant targets work; outside/container/ancestor targets give `layout.cycle`. Spec FR-036, contract P4, research R4, T027, T028, quickstart step 7 |
| B2 | L | Key entity "Theme version pin" outdated after the collapse to `@1` | Renamed |
| B3 | L | FR-017 "no `@2` anywhere" contradicts the migration note | Exception stated |
| B4 | L | Contract gaps: `max-width` with a fixed default width, odd-thousandth rounding example, connector behavior | Added to D3, A2, P7 |
| B5 | L | No exemplified no-`at` case at the root | Covered by `anchor-no-at` fixture and example |

Re-check: all FRs still map to tasks (FR-036 now T027 and T028); no orphan tasks; no constitution conflicts; no unresolved markers in spec.md. Result: **ready to implement**.
