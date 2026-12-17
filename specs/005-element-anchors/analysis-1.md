# Analysis Report (pass 1): spec 005

Non-destructive cross-check of spec, plan and tasks. Severity: H high, M medium, L low.

| ID | Sev | Finding | Resolution |
|---|---|---|---|
| A1 | M | T021 (new default) breaks fixtures until T023 adds explicit anchors; separate commits would be a broken build | T021 and T023 are one commit (tasks.md) |
| A2 | M | T028 (tight bounds) changes container fixtures until T029 re-derives them | T028 and T029 are one commit |
| A3 | M | No decision on bumping the format version `boxscape: "0.1"` | Research R13: no bump in development, recorded in migration |
| A4 | M | `fit`-valued size token referenced as `$size.box.height` in an element `size` was undefined | Research R14, contract D4, test in T012 |
| A5 | M | CLI/MCP help text and tool descriptions may state the old meaning of `at` or old spellings; no task | T035a added |
| A6 | M | New loops must spend the work budget (INV-S1) | Added to T028 |
| A7 | L | Overview said "two things" while the spec describes four changes | Reworded |
| A8 | L | Text and container anchors lacked an explicit test | Added to T020 |
| A9 | L | Rename table lists old words that the spelling guard must allow | Allow-list file named in T003 and contract S3 |

Coverage: every FR maps to at least one task (FR-001 to FR-008: T017 to T023; FR-009 to FR-016: T009 to T015; FR-017/018: T009, T010; FR-019 to FR-022: T017 to T019; FR-023 to FR-027: T032 to T038; FR-028 to FR-032: T003 to T008, T037; FR-033 to FR-037: T026 to T029; FR-038: T033; FR-039 to FR-041: T017, T020, T040). No constitution conflicts. No unmapped tasks.
