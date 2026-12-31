---
name: draw-sequence-diagram
description: Draw sequence diagrams with boxscape - participants, lifelines, messages in order, activations, alt/opt/loop/par fragments, notes, dividers and agent or tool icons. Use when asked for a sequence diagram, an interaction, a request flow over time, a protocol exchange or an agent conversation.
---

# Draw a sequence diagram

Read `draw-diagram` first for the workflow and format basics.

## The recipe

1. **One `type: sequence` element** holds the whole interaction. Set no positions or sizes: spacing follows the labels.
2. **`participants`** is a mapping from id to name, left to right in the order written. Put whoever starts on the left and keep those that talk most next to each other. Use a mapping for `kind` (`actor`, `database`, `queue`, `boundary`) or `icon` (`ai:agent`, `ai:tool`, `aws:lambda`).
3. **`steps`** is a list in time order. A message is `from`, `to` and `text`, with `type: reply` for answers, `async` for one-way sends and `stream` for answers that arrive in parts.
4. **Activations**: `activate: true` on the call, `deactivate: true` on the answer.
5. **Branches**: `fragment: alt` with `text` (the condition), `steps` and `else: [{text, steps}]`; also `opt`, `loop`, `par`, `critical`, `break`, `group`.
6. **Asides**: `note` with `over`, `left-of` or `right-of`; `ref` with `over`; `divider` for a section; `delay` for time passing.
7. **Lifetimes**: `create: true` on the message that starts a participant, `destroy: true` on the one that ends it. Leave out `from` or `to` for a message from or to outside.

Keep labels short and the participants few (about six). Split a long story into several diagrams and link them with `ref`.

## Examples

| Need | Example |
|---|---|
| A call and its answer | [request-reply](examples/request-reply.boxscape.yaml) |
| Fragments, groups, notes, an agent and a database | [order](examples/order.boxscape.yaml) |

## Check before you finish

Render and look: messages read top to bottom, every activation ends where the work does, frames hold only their own steps.

## Gotchas

### A participant that was never declared

**Cite:** `ref.unknown_participant`. **Avoid:** declare every participant before using its id. **Fix:** add it under `participants`, or correct the id.

```yaml expect=ref.unknown_participant
boxscape: "0.1"
title: A misspelled receiver

elements:
  call:
    type: sequence
    participants:
      client: Client
      server: Server
    steps:
      - from: client
        to: sever
        text: GET /orders
```

```yaml
boxscape: "0.1"
title: A declared receiver

elements:
  call:
    type: sequence
    participants:
      client: Client
      server: Server
    steps:
      - from: client
        to: server
        text: GET /orders
```
