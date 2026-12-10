# v0.15 state machines

## Ambition lifecycle

```mermaid
stateDiagram-v2
    [*] --> Available
    Available --> Tracked: player selects
    Tracked --> InProgress: qualifying committed event
    InProgress --> MilestoneComplete: criteria satisfied
    MilestoneComplete --> InProgress: next milestone
    MilestoneComplete --> Completed: final milestone receipt
    Completed --> Continuing: player keeps playing
    Tracked --> Untracked: guidance hidden
    InProgress --> Untracked: guidance hidden
    Untracked --> Tracked: player resumes guidance
    Continuing --> [*]: campaign closed normally
```

Untracking does not delete authoritative progress. A completed receipt is immutable. Current prosperity or treaty status may later decline and is shown separately from historical completion.

## Tutorial lifecycle

```mermaid
stateDiagram-v2
    [*] --> Eligible
    Eligible --> Offered
    Offered --> Active: player accepts
    Offered --> Skipped: player declines
    Active --> Waiting: prerequisite unavailable
    Waiting --> Active: valid target available
    Active --> Completed: real outcome observed
    Active --> Skipped
    Completed --> Reviewable
    Skipped --> Reviewable
```

Lesson completion is idempotent. Presentation pauses do not pause the simulation unless the player explicitly pauses the game. Review mode does not reissue construction or resource commands.

## Scenario authoring lifecycle

Draft → validated → previewed → exported → admitted. Editing after validation invalidates the prior validation stamp. Preview results record package hash and seed. Export preserves namespaced identities and dependencies; admission checks the exported bytes again.

## Save lifecycle

```mermaid
flowchart TD
    A[Request save] --> B[Capture coherent authority snapshot]
    B --> C[Write temporary artifact]
    C --> D[Verify complete artifact]
    D --> E{Valid?}
    E -->|Yes| F[Atomically replace target slot]
    E -->|No| G[Retain previous save and report failure]
    F --> H[Rotate backups under policy]
```

The exact storage implementation belongs to the save subsystem, but the user-visible promise is atomic replacement and preserved previous validity. A UI success notification occurs only after the committed result.

## Settings transitions

| Setting type | Application boundary | Persisted where | Required explanation |
|---|---|---|---|
| UI scale or audio | Immediate local preference | Client preferences | Preview and revert available |
| Threat frequency | Next eligible event scheduling boundary | World policy | Existing events unchanged |
| Aging multiplier | Recorded simulation tick | World policy and age epochs | Future aging only |
| Tutorial visibility | Immediate presentation | Player preferences | No change to world state |
| Creative resource creation | Explicit command commit | World receipts | Source and quantity visible |
| Content family generation | Future generation boundary | World manifest | Existing entities retained or explicitly resolved |

## Recovery invariants

A stale dashboard cannot apply a command to a different resident after sorting. A failed migration cannot overwrite its source. A duplicate ambition event cannot award twice. A tutorial target's death cannot resurrect it. A setting change cannot retroactively recalculate birthdays with a different history.
