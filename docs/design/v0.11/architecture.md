# v0.11 architecture and data flow

## Current versus intended topology

The inspected baseline contains separate pawn, settlement, faction, and world aggregate models.
This diagram is a target, not a claim that adapters already exist.

```mermaid
flowchart TD
    C[Client input] --> S[Authenticated server command]
    S --> V[Validation and reservation]
    V --> T[Authoritative transaction]
    T --> P[Canonical people and places]
    T --> G[Canonical lots and custody]
    T --> E[Committed facts and receipts]
    P --> Q[Bounded authorised queries]
    G --> Q
    E --> Q
    Q --> U[Client views and explanations]
    M[Public mod interfaces] --> V
    L[Legacy codecs] --> A[Transactional adapters]
    A --> V
```

## Ownership boundaries

| Surface | Authority | Derived or transient state |
|---|---|---|
| Pawn identity and life | Canonical person components | Roster ordering, selected sprite |
| Position and world | One located-entity reference | Camera and navigation previews |
| Goods | Item lot and custody records | Inventory totals and carried icon |
| Work | Job state and reservation records | Progress bar and predicted finish |
| Combat | Same people plus combat activity | Target highlights |
| Settlement | Buildings, rooms, memberships | Cached room graph and UI summary |
| Time | Saved server tick and calendar epoch | Local formatted date |
| Trade/travel | Committed manifest and receipt | Route preview and estimated arrival |

## Proposed integration surfaces

Use current modules under `content/base/rules/src/pawns/`,
`content/base/rules/src/rules/settlement/`, and `content/base/rules/src/rules/realm/`
as adapter boundaries. These are existing source areas; new internal module names are future design.
The server's colony protocol accepts commands and projects committed state.
The client consumes projections; it cannot authoritatively create goods or advance jobs.
The mod host retains atomic storage operations and bounded guest access.

## Tick responsibilities

1. Admit authenticated commands in deterministic order.
2. Resolve definitions and validate affected current revisions.
3. Produce reservations and transaction plans.
4. Execute domain stages inside their existing public phases.
5. Commit edits and publish facts exactly once.
6. Advance bounded processing queues and persist their cursors.
7. Expose committed receipts and revisioned projections.

Domain cadence may reduce work frequency but cannot suspend direct avatar commands or silently
remove social decisions at large populations. Backlog age is a measured outcome, not hidden debt.
Cross-domain callbacks must not recursively execute another complete simulation tick.

## Failure containment

No partial admission on invalid decode. No partial resource transfer on failed validation.
An unsuccessful mod transaction leaves authoritative storage unchanged and reports a bounded error.
Derived indexes may be invalidated after a commit; consumers must detect revision mismatch.
Saving captures queues, reservations, cursors, and commitments at a consistent tick boundary.

## Background policy

Keep identity and custody exact. Anonymous ecological aggregates cannot replace residents or livestock.
Detailed regions activate for combat, floods, treatment, births, and deaths that require local context.
Batching background production must execute equivalent resource reservations and consumption.
Equality is required for resumed execution with the same detail schedule; different detail schedules
must preserve conservation and lifecycle obligations, not necessarily identical incidental dialogue.
