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
