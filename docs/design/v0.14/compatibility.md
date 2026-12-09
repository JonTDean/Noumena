# v0.14 persistence, multiplayer and compatibility

## Save obligations

Persist machine work, escrow, operating costs, output commitments, network revisions, circuit memory, graph rebuild cursors, train occupancy, vehicle cargo, passenger identity, shipment receipts, contract terms, treaty deadlines, site history and anomaly timers.

Derived render paths and cached charts may be rebuilt. Authoritative traversal order, reservation state and random-stream position may not be reconstructed with a different order and called equivalent.

## Migration policy

Follow [shared contracts](../expansion/contracts.md). New features use versioned optional records and package-state migrations. Do not change game/API/save/protocol numbers merely because this document is numbered v0.14. The integration task records the actual admitted versions before selecting necessary changes.

Legacy aggregate world stocks cannot be blindly added to newly physical inventories. Establish whether each old field is an independent store or a derived summary. Use schema provenance and known migration mappings; ambiguous ownership produces an actionable recovery report with original bytes preserved.

Existing routes lacking new fields receive deterministic safe defaults: no inferred passenger identities, no generated cargo, no automatic departure until their existing route can be validated. Do not materialise imaginary defenders or foreign stock during migration.

## API compatibility

Existing public record layouts remain available through adapters. Added utility or vehicle features use explicit capabilities and definitions. Old mods can continue operating represented fields; they cannot erase new fields by writing a legacy projection. Native and WASM execution must have equivalent observable transactions for supported rules.

## Multiplayer ownership

- A session controls only its authorised colonies or co-op grants.
- Trade acceptance validates the actor against the party, not a client-supplied faction number.
- Transit permission does not imply ownership of cargo, passengers, or track.
- Shared infrastructure has explicit use and maintenance permissions.
- Revision conflicts return current revision and reason; they do not silently overwrite another player's route.
- Query scopes hide private inventories and undiscovered sites.
- Disconnects do not cancel committed cargo or duplicate pending contracts.

## Reconnect procedure

Client reconnects → re-establish session rights → request current projection revision → reconcile acknowledged request IDs → discard stale previews → display authoritative ongoing orders. It must not resubmit every visible ghost as new construction.

## Background rules

```mermaid
sequenceDiagram
    participant V as View manager
    participant S as Domain scheduler
    participant L as Canonical state
    V->>S: Region leaves focus at tick T
    S->>L: Persist cursors and deadlines
    S->>S: Batch only equivalent bounded work
    S->>S: Promote consequential event region
    S->>L: Commit real outcomes
    V->>S: Focus returns at tick U
    S->>L: Resume exact entities and commitments
    L-->>V: Current projection and activity history
```

At every batch boundary, the same inventory conservation and permissions apply as in focused execution. Late joins cannot replay a completed contract reward. Switching focus cannot reset circuit latches, maintenance, spoilage, morale or anomaly escalation.

## Missing content

A missing required machine or anomaly definition blocks affected package admission with explicit IDs. A supported replacement migration may map definitions and preserve resources. “Unknown machine becomes empty ground” is not an acceptable generic fallback.

## Required fixtures

Save before/after production commit; loaded train at junction; boat in lock; transfer awaiting receipt; partially delivered contract; active battle with wounded actors; investigated site with taken reward; escalating anomaly; background factory at event deadline. Each fixture has expected semantic invariants and deterministic continuation hashes for the same ruleset.
