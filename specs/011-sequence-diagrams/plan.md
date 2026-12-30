# Implementation Plan: Sequence Diagrams (011)

Spec: [spec.md](spec.md). Contract: [contracts/sequence.md](contracts/sequence.md).

- A new element type, so it composes with containers, themes, icons and `size` like a table does.
- Model `model/sequence.rs`; reader and canonical form beside the table's.
- Validation `validate/sequence.rs` walks the steps once, tracking activations and lifetimes.
- Layout `geom/layout/sequence.rs` is a pure function of the text sizes: it returns a size and
  primitives relative to the element's corner, which are then translated.
- Rendering `render/sequence.rs` draws the primitives with the part styles.
- Limits: participants and steps count against `limit.elements`; fragments nest to `limit.depth`.
- No new dependencies.

Not in this feature: callouts aimed at one participant or message (they can aim at the element).
