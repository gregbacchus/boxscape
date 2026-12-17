# SC-005 Agent Trial Protocol

**Goal (SC-005)**: an AI agent that has read only the format documentation can author a valid diagram
on its first attempt, or fix it in at most one repair round using the diagnostics.

**Status**: manual; run before the feature is declared complete. Record results in the table below.

## Setup

- Give the agent only: the published format reference (`website/` pages, or `schemas/` plus
  `README.md`) and a way to run `boxscape`-core validation (a test harness that prints
  the `ValidationReport` JSON). No example files other than those in the documentation.
- Fresh context per trial. Use at least two different agent models.

## Prompts (one trial each)

1. "Draw a three-tier web architecture (client, API, database) with labelled connectors."
2. "Draw a swim-lane board with three lanes and two cards per lane, styled with the dark theme."
3. "Draw a service diagram where two connectors fan out from one box using different anchors, and a
   third uses an elbow route with one waypoint."
4. "Restyle the first diagram with a custom class, a token override and a container-scoped style."

## Pass criteria (per trial)

- The final document has no `error` diagnostics.
- It needed at most **one** repair round (the agent sees the report once and resubmits once).
- Round-trip: canonical text re-loads with an identical model (INV-D1).

## Success threshold

At least 90 % of trials (across prompts and models) pass. Any failing trial gets a note naming the
diagnostic or documentation gap; fix the docs or the hint text, then re-run that prompt.

## Results

| Date | Model | Prompt | Repair rounds | Pass | Notes |
|---|---|---|---|---|---|
| 2026-12-17 | haiku | 1 three-tier | 1 | pass | Unclear whether a connector with no `ends` draws a marker; no worked connector with `ends` and `labels` together |
| 2026-12-17 | haiku | 2 swim lanes (dark) | 1 | pass | Unclear how to arrange several lanes (stack vs `at`); where the dark theme puts the lane header |
| 2026-12-17 | haiku | 3 fan-out + elbow waypoint | 1 | pass | `via` coordinate space not stated; `examples.md` too large to read in one go |
| 2026-12-17 | haiku | 4 class + token + container-scoped style | 2 | pass | Round 1 used `$colour.brand` without defining it (`ref.unknown_token`); docs never said tokens must be defined |
| 2026-12-17 | haiku | 5 e-commerce (19 elements, 4 containers, 15 connectors) | 1 | pass | Not stated that connectors reference nested elements by bare global id; whether `layout` is needed when children use `at` |
| 2026-12-17 | sonnet | 1 three-tier | 1 | pass | none |
| 2026-12-17 | sonnet | 2 swim lanes (dark) | 1 | pass | Unclear whether lanes need explicit sizes |
| 2026-12-17 | sonnet | 3 fan-out + elbow waypoint | 1 | pass | `via` plain numbers vs expressions not stated |
| 2026-12-17 | sonnet | 4 class + token + container-scoped style | 1 | pass | No explicit container-scoped `styles` example |
| 2026-12-17 | sonnet | 5 e-commerce (22 elements, 6 containers, 15 connectors) | 1 | pass | Nested connector references by bare id not stated |

## Outcome

10 of 10 trials passed (100 %, threshold 90 %): 9 on the first attempt, 1 after one repair round. Every final file was re-validated independently by the person running the trials (0 errors, 0 warnings) and its canonical form was checked to be idempotent. Trial 5 on both models matches the SC-005 shape (about 20 elements, nested containers, 15 connectors).

Caveats, stated plainly:
- Each agent was told to read only the documentation bundle; that was an instruction, not an enforced sandbox, so I cannot prove none of them looked elsewhere.
- Prompts 1 to 4 are small. Only prompt 5 exercises the SC-005 scale, with one trial per model, so the 80 % first-attempt threshold is supported by two data points at that scale.
- The agents are the same model families as the author of the docs and the format; a weaker or unrelated model may fare worse.
- The validator was a throwaway harness around `boxscape-core::load`, not a shipped CLI.

## Documentation fixes made as a result

- Tokens must be defined by a theme or the diagram's own `tokens:` (styling guide).
- Container-scoped styles now have a tested worked example, `examples/styling/container-scoped.boxscape.yaml`.
- Connectors reference nested elements by bare global id, live at the top level, and use root-space coordinates; `via` accepts plain numbers; no `ends` means no marker (connectors guide).
- `layout` is optional on containers (layout guide).

Not addressed: how to arrange several lanes into a board and where themes place lane headers, which depend on the layout feature (002).
