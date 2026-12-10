---
tags: [decision, atlas]
---
# Decision - hosting Atlas

- Date: {{hier}}
- Status: taken
- Who decides: [[Camille Martin]]

## Context

For [[Project Atlas]], we have to choose where the files will go.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| New on-site server | full control | to buy, to maintain |
| External hosting | backups included | dependency, monthly cost |
| Do nothing | no effort | the backups keep failing |

## Decision

External hosting, with an on-site backup copy once a week.

## Consequences

- The cost becomes monthly.
- The cutover plan must allow for the duration of the copy.

## Follow-up

- [ ] @me review the contract before signing ({{demain}})
