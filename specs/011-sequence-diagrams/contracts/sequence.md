# Contract: `sequence` element (feature 011)

```yaml
type: sequence
autonumber: true
participants:              # id -> text, or a mapping; authored order is left to right
  user:
    text: Customer
    kind: actor            # service (default) | actor | database | queue | boundary
  api: Orders API
  bot:
    text: Agent
    icon: ai:agent
groups:                    # named bands behind adjacent participants
  backend:
    text: Backend
    participants:
      - api
      - bot
steps:                     # order is time; each step is exactly one kind
  - from: user             # message; omit from (found) or to (lost), not both
    to: api
    text: Place order
    type: sync             # sync (default) | async | reply | stream
    activate: true         # the receiver starts an activation
  - from: api
    to: user
    text: Accepted
    type: reply
    deactivate: true       # the sender ends its latest activation
  - fragment: alt          # alt | opt | loop | par | critical | break | group
    text: in stock
    steps: []
    else:                  # alt, par and critical only
      - text: otherwise
        steps: []
  - note: Cached for 5 minutes
    over: api              # or a list; or left-of: / right-of:
  - ref: Authentication
    over:
      - user
      - api
  - divider: Fulfilment
  - delay: 5 minutes later
```

`create: true` on a message draws the receiver's head where the message arrives; `destroy: true`
ends the receiver's lifeline there. Participants and steps take `class`.

## Layout

All heads have one width and one height. Lifelines are spaced so that every label fits between the
ends of its message; labels wrap at `text.wrap` (the theme's default, 200). Heights accumulate in
step order. The element is as large as this, unless `size` says more.

## Diagnostics

- `ref.unknown_participant` (error)
- `sequence.not_active` (error): `deactivate` with nothing active
- `sequence.lifetime` (error): a message to or from a participant before `create` or after `destroy`
- `sequence.reply_without_call` (warning)

## Styles

Parts of `sequence`: `participant`, `lifeline`, `message`, `activation`, `fragment`, `note`,
`group`.
