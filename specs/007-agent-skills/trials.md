# Agent trials (SC-002)

**Status: method written, runs not yet performed.** The runs need fresh agents with and without skills installed, and an operator to start them; none were run in the implementation session, so no results are claimed here.

## Method

For each specialist, start a fresh agent that has only the `boxscape` binary (or MCP server). Give it the prompt below. Run it at least 5 times with skills installed (`boxscape skills install --claude <dir>`) and 5 times without. For each run record: the number of render attempts to a clean result, the errors and warnings of the first render (diagnostic codes), and whether the final PNG looks right on inspection. Compare first-render error and warning counts with and without skills.

## Prompts

| Specialist | Prompt |
|---|---|
| `draw-flowchart` | Draw a flowchart of an order checkout: validate cart, check stock (decision), take payment (decision with retry), confirm or cancel. |
| `draw-swimlane-diagram` | Draw a swim lane diagram of a support ticket across Customer, Support and Engineering, including an escalation. |
| `draw-architecture-diagram` | Draw a three-tier architecture with a load balancer, two app services, a cache and a database, grouped by tier. |
| `route-diagram-connectors` | Draw six services where every service calls a shared gateway, with labeled connectors and no crossings through boxes. |
| `fit-diagram-text` | Draw a service catalog of six boxes with long descriptions, version badges and a muted caption each. |

## Results

Not run. Fill in one table per specialist: run, skills (yes/no), renders to clean, first-render codes.
