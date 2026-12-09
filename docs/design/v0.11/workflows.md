# v0.11 player workflows

## WF11-01 — Ore to equipped tool

Prerequisites: controlled pawn, accessible deposit, recipe knowledge, fuel, workshop, output space.
1. Inspect the deposit and its expected material yield.
2. Designate mining or directly mine in Avatar mode.
3. Observe the depleted terrain and resulting ground lot.
4. Assign storage and watch that same lot become carried, then stored.
5. Queue smelting; observe reservation, delivery, fuel expenditure, and output.
6. Queue a tool recipe and equip its actual output.
7. Use the tool and inspect condition/wear.
Failure: blocked access explains the unreachable segment; no work or inputs are fabricated.
Recovery: remove obstruction or choose another route; reserved goods are retained only while useful.

## WF11-02 — Switch control during work

1. Begin autonomous construction with delivered materials.
2. Select the worker and switch to Avatar mode.
3. Issue a direct movement order; inspect the interrupted construction state.
4. Cancel or resume construction explicitly.
5. Switch back to Colony mode and inspect priorities and persistent progress.
The avatar designation does not duplicate the pawn, grant inventory, or bypass material costs.
Hold remains explicit until cancelled; mode switching is not implicit cancellation.

## WF11-03 — Cancel after partial production

1. Queue a powered recipe with known inputs and fuel.
2. Wait until part of its work and operating energy have been spent.
3. Cancel through the order UI.
4. Inspect returned unused escrow and the spent-cost receipt.
5. Retry the same cancellation request after reconnect.
No second refund occurs. If return storage is unavailable, keep the lot in a named recoverable
location and expose the blocked return; never drop it from accounting.

## WF11-04 — Carry goods through a gate

```mermaid
sequenceDiagram
    participant Player
    participant Server
    participant Source
    participant Manifest
    participant Destination
    Player->>Server: Request travel with selected resident and lots
    Server->>Destination: Validate access and capacity
    Destination-->>Server: Reservation
    Server->>Source: Validate custody and revisions
    Server->>Manifest: Commit departure
    Manifest->>Destination: Commit arrival
    Destination-->>Player: Arrival receipt and current identities
```

Disconnect after departure must not put a second resident at source. If arrival becomes blocked,
manifest custody persists and the player sees a recovery action. Reopening the world selects the
same resident and references family members still living elsewhere.

## WF11-05 — Raid and treatment

1. Rally actual selected residents; equipment and distance matter.
2. Allow an injury and inspect the same resident's work capability.
3. Assign treatment with a real caregiver and supplies.
4. Save during treatment, reload, and inspect remaining duration and consumption.
5. Check relationship memory only for participants or witnesses with valid knowledge.
The game may not manufacture a defender to replace an unavailable selected resident.

## WF11-06 — Understand rejection

A command shows Pending while awaiting acknowledgement. Rejected shows a stable reason and affected
target. Clicking the reason opens the relevant object or policy. Retry is a deliberate new request
unless the transport is resending the same unacknowledged operation.
Examples: missing inputs opens recipe demand; inaccessible container opens access policy;
stale revision refreshes the selection; unsupported legacy operation links migration guidance.
