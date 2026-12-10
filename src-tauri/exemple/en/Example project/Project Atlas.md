---
date: {{aujourdhui}}
type: project
tags: [project, atlas]
---
# Project Atlas

A made-up example: replacing an old file server with new hosting. The names and the figures are fictitious.

- Status: in progress
- Owner: [[Camille Martin]]
- Due date: end of the quarter

## Why

The current server is no longer maintained and its backups fail one time in ten: see [[Incident - failed backup]].

## Expected result

- The files are on the new hosting, with a checked backup every night.
- The old server is shut down.

## Milestones

| Milestone | Target date | Status |
|---|---|---|
| Choice of hosting | {{hier}} | done |
| Trial copy | {{semaine}} | in progress |
| Cutover | to be set | to come |

## How it goes

```mermaid
flowchart LR
    A[Choice] --> B[Trial copy]
    B --> C{Checks}
    C -- good --> D[Cutover]
    C -- bad --> B
    D --> E[Old server shut down]
```

## Decisions

- [[Decision - hosting Atlas]]

## Meetings

- [[Atlas check-in]]

## Actions

- [ ] @camille write the cutover plan ({{semaine}})
- [ ] @sacha measure the volume to copy ({{demain}})
- [x] @me list the shared folders
