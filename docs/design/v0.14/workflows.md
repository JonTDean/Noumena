# v0.14 player workflows

These workflows are acceptance inputs. Each can begin from a normal save, use ordinary player commands, and end with inspectable state.

## W14-01 — Build a useful production line

**Prerequisites:** metallurgy unlocked, ore and fuel available, accessible construction site, authorised builder.

1. Select the intended final product and inspect its recipe chain.
2. Place furnace and workshop ghosts; UI shows materials and access cells.
3. Reserve and deliver materials through ordinary construction jobs.
4. Connect power where required and commission machines.
5. Set input filters and an output stock target.
6. Observe lots move from deposit to storage to machine escrow to output.
7. Add an assembler or inserter only after the manual chain works.

**Failure/recovery:** missing fuel links to eligible stores; output blockage shows occupied/reserved capacity; cancelling returns unspent escrow. A rejected placement must leave neither a ghost nor a debit.

**Evidence:** starting ore/fuel, consumption receipts, completed outputs, machine work, and final stock reconcile.

## W14-02 — Diagnose a blackout

1. A power alert identifies affected network and time.
2. Open supply/demand history and locate exhausted fuel or disconnected node.
3. Inspect allocation priorities and current battery state.
4. Temporarily prioritise clinic/cold storage or shed nonessential load.
5. Restore fuel or connection and inspect recovery.

Manual priority changes require authority; invalid remote edits are rejected. Food spoilage and clinical consequences already incurred remain real after power returns. A network chart must distinguish production capacity from actually delivered energy.

## W14-03 — Expand a railway

1. Preview track geometry, clearance and grade.
2. Construct connected segments and commission signals/stations.
3. Define route stops and departure conditions.
4. Assign a locomotive, compatible wagons and required operator.
5. Reserve a loading job and observe custody enter the wagons.
6. Watch block occupancy as the train traverses a junction.
7. Edit the route at a safe stop.

Trying to remove an occupied block highlights the occupying train and offers stop/reroute/tow actions. It never deletes the train to satisfy construction. A driver lost to injury stops service safely and creates an actionable replacement need.

## W14-04 — Canal freight

1. Inspect navigable depth, width and bridge clearance.
2. Build docks and connect warehouses to their loading points.
3. Configure a lock between different water levels.
4. Assign a boat whose draft fits the route.
5. Load cargo, reserve the lock and complete a crossing.
6. Observe water consumed or transferred during lock operation.

A drought may invalidate the route. The player can wait, pump water, unload to a smaller boat, or choose land transport. The original lot stays with its current custodian throughout.

## W14-05 — Contract through three worlds

```mermaid
sequenceDiagram
    participant P as Player
    participant M as Market
    participant F as Freight planner
    participant R as Recipient
    P->>M: Inspect stock and delivery terms
    P->>M: Accept bounded quantity
    M->>F: Reserve goods and payment terms
    F-->>P: Show rail boat and gate legs
    P->>F: Authorise service
    F->>R: Deliver exact lots
    R->>M: Accept quantity and quality
    M-->>P: Settlement receipt and reputation effect
```

Partial delivery pays only the contract's specified proportion or waits for completion, according to its authored terms. These terms are visible before acceptance. Expiry records delivered and undelivered quantities separately. A disconnect after delivery cannot cause a second payout.

## W14-06 — Rescue disabled cargo

A vehicle is damaged between stops. Open the incident, inspect survivors, cargo and terrain. Assign towing or rescue with suitable access. Transfer passengers and recoverable lots to a rescue vehicle using normal reservations. Repair or salvage the disabled vehicle. If access is impossible, mark the site for a future expedition; do not silently grant the cargo at the destination.

## W14-07 — Resolve a territorial dispute

Inspect the claim, underlying incident and available evidence. Propose access, restitution, withdrawal or negotiation. Show who is authorised to agree. If the player chooses conflict, draft actual residents, equip them from stores and issue orders. After resolution, handle casualties, prisoners, repair and revised access. Friendly personal relationships may affect negotiation scores but cannot sign away colony property.

## W14-08 — Investigate a dangerous site

Survey from outside, gather clues, equip an expedition, and plan return transport. Choose study, extraction, containment, withdrawal or destruction where the site permits. Costs and uncertainty are disclosed at the level the colony knows. Persist investigated clues and taken rewards. A save/load or focus change cannot refresh the same artifact.

## W14-09 — Operate while away

Set production targets, supply reserves, service routes and notification policies. Leave the world. On return, inspect a chronological summary of jobs completed, goods moved, incidents, and unresolved blockers. Drill into actual receipts and entities. A health emergency or battle is processed through detailed actors even without a viewing client.

## Avatar and colony parity

An avatar can load a cart, repair a pump, activate a gate, fire an equipped weapon or investigate a clue using the same costs and permission checks as assigned jobs. Colony mode offers batching and scheduling; it does not offer free resources or privileged outcomes.
