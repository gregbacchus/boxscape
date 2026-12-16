---
name: diagram-testing
description: Choose and write the right tests for boxscape (unit, proptest properties, insta snapshots, CLI and MCP protocol tests) tied to invariant IDs. Use when adding tests for parsing, validation, layout, rendering, CLI, or MCP behaviour.
---

# diagram-testing

Pair with `red-green-refactor`: failing test first, for the right reason.

| Target | Technique | Invariants |
|---|---|---|
| Parser/serializer | `proptest` round-trip; arbitrary-bytes no-panic | INV-M1, INV-S2 |
| Validation | unit + `insta` snapshots of the full error list | INV-I4, INV-C2 |
| Layout | `proptest`: no overlaps, finite coords, determinism | INV-M5, INV-D1 |
| Rendering | `insta` snapshots on `examples/`; escaping tests with hostile text | INV-D1, INV-S3 |
| Limits | oversized/deep/huge inputs yield `limit_exceeded` | INV-S1 |
| CLI | `assert_cmd`: exit codes, stdout vs stderr, JSON shape | INV-C4, INV-I1 |
| MCP | scripted stdio client; no stray stdout bytes | INV-I2, INV-C5 |

Tips: name tests after the invariant they guard (`inv_m1_roundtrip`); keep tests hermetic (no network, clock, cwd); review snapshot diffs by hand, never blanket `cargo insta accept`; put shared diagrams in `examples/`.
