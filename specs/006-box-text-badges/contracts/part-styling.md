# Contract: styling parts

Covers FR-010, FR-025, 003 theme rules.

- New selector parts `::badge` and `::zone` (added to `SLOTS`). A part is a subject of type `box` with the part's slot and classes (`shape-<shape>` plus explicit classes). Unslotted rules never match parts and slotted rules never match boxes (existing behavior).
- Built-in rules (all four themes): `box::badge`; `.H::badge` for the seven hues; `.muted`, `.muted::zone`, `.muted::badge`; `.small`, `.small::zone`, `.small::badge`.
- Part cascade: inherited text properties of the box's effective style → matching rules by specificity → the part's own `style`. Non-inherited box properties (fill, stroke, padding, radius) do not flow from the box into a badge.
- `text.gap`: length, default `$space.2`, set on the box (rules, `styles`, own `style`); not inherited.
- Token `radius.pill: 999`.
- The theme hash pin changes once; the change is deliberate.
