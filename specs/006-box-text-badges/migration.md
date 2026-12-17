# 006 migration notes

## Baseline (T001)

All gates green on `main` + spec commits. `Body::Box` construction/match sites to update in T007: see `grep -rn "Body::Box" crates`.

## Snapshot verdicts

- `default/text/badge`, `badge-connector`, `zones`, `zones-fit`: new, each viewed (pill on the corner, connector stops at the pill, zones in place, fit boxes as derived).
- No pre-existing snapshot or geometry fixture changed (SC-005); the only deliberate pin change is the built-in default theme hash (badge, zone, muted, small rules, `radius.pill`, `text.gap`).

## Findings during implementation

- A first perf run of 5,000 badged boxes took 12 s: `effective_part_style` looked the element up by walking the whole diagram. Part styles are now computed from the element chain (layout at node build, render from its chain) and the run takes 0.5 s (`geom_perf`).
- FR-005 was amended: a plain `text: ""` stays valid so existing documents are unchanged.

## Adversarial review (T035)

Probed odd inputs (zero and one-unit sizes with `max-width`, every zone on a lying cylinder, clipped container, connectors to badged anchors): no panic, sane warnings. Found and fixed: `layout.badge_overlap` only checked the center text, so a badge over a corner zone was missed (now every text counts; test added). Known limit, documented: slot-content boxes have no id and show no badge. Per-zone wrapping on turned slot text is not applicable (slot text is a single text).
