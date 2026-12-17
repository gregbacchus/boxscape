# Contract: Panning Containers

Implements FR-033 to FR-037. Amends 002 `layout.md` L2 (`fit`), L6, L10.

## P1. When it applies

Per axis, to a container whose size rule on that axis is `fit` or `auto` (or absent). Fixed, `fill` and percent axes do not pan. The diagram root keeps its canvas rule (`canvas.size: auto`).

## P2. Bounds

`lo` and `hi` are the minimum start and maximum end, in the container's local coordinates, of:

- **in-flow children** (children without `at`): for `stack`, `flow` and `grid` containers `lo = 0` and `hi = plan.extent`, exactly as before (children start at the local origin, margins included); for `none` containers the arranged rectangles, whose anchor-shifted starts may be negative;
- **explicit children** (with `at`): `[pos, pos + size]` (boxes, no margins, as before).

With no children `lo = hi = 0`. Natural size = `hi − lo` + the container's content inset (padding and reserved slot bands) on that axis; slot content may still widen it (L7). `min`/`max` clamp after.

## P3. Local origin

The container's local origin lies at `box origin + content offset + pan`, where `pan = −lo` on a panning axis and 0 otherwise. Children's positions (`at`, flow rectangles) are measured from the local origin. Published as `origin` (diagram space) in resolved geometry, for containers only.

## P4. Relative references

A child on a panning axis whose `at` or size on that axis is a *relative reference* is handled by target:

- target **inside the same container** (a sibling, or any descendant of a sibling): allowed. The child's local coordinate is the target's coordinate measured in the container's local space plus the offset (the container origin cancels), so it does not depend on the pan.
- target is the container, one of its ancestors, or any element **outside** the container: `layout.cycle` (its position needs the container origin, which needs its position). Hint: give the container a fixed size on that axis, use fixed coordinates, or reference a sibling.

A percent `at`/size inside a fit axis was already `layout.cycle`.

## P5. Warnings

`layout.overflow` is never produced on a panning axis. On other axes it behaves as before.

## P6. Invariants

- Adding or removing a child never changes another child's `at`, or the relative offset between two other children.
- A container with only in-flow children in stack, flow or grid mode resolves exactly as before this feature.
- The root canvas is unchanged.

## P7. Connectors

Connector waypoints, label positions and attachment points are resolved from the elements' absolute boxes and are unaffected by panning except through the elements' moved boxes. Connector coordinates are in the owning container's space, as before, and use that container's local origin when it pans.
