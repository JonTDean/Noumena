# v0.14 architecture and data flow

This is a proposed architecture. Existing realm rule modules are under `content/base/rules/src/rules/realm/`; their presence does not prove these expanded systems are connected.

## Authority map

| Concern | Authority | Derived readers |
|---|---|---|
| Machine identity and location | Shared entity/building components | Client, navigation, network inspectors |
| Goods and currency | Canonical custody/transaction service | Station, trade, vehicle and HUD queries |
| Network topology | Domain graph with persisted revision | Circuit, routing, machine connectivity |
| Movement | Authoritative navigation and reservation systems | Render interpolation |
| Treaty and contract | Faction/institution records with session permissions | Route access and diplomacy UI |
| Site history | World-local persistent site records | Discovery UI and scenario director |
| Background work | Same domain records and scheduled events | Aggregate overview |

## Integrated flow

```mermaid
flowchart TD
    P[Player or autonomous request] --> A[Validate authority and definitions]
    A --> R[Reserve inputs and destination]
    R --> S[Schedule work or journey]
    S --> N[Request energy path and access]
    N --> W[Perform bounded useful work]
    W --> C[Commit resources and effects]
    C --> E[Publish domain facts]
    E --> Q[Update query projections]
    Q --> U[HUD maps and alerts]
    N --> B[Blocked reason]
    B --> S
```

## Scheduling contract

Retain the existing public phase order. New substages execute within their owning declared phase; no phase is reordered merely for this milestone.

1. Admit authenticated commands and manual overrides.
2. Reconcile changed topology and invalidate stale reservations.
3. Sample sensors from the committed snapshot and evaluate bounded circuits.
4. Allocate energy, fluid and machine capacity.
5. Advance production, loading and construction jobs.
6. Advance safe vehicle movement and transfers.
7. Resolve combat, damage and consequent cancellations in the owning combat phase.
8. Publish facts, update deadlines and build bounded query pages.

An implementation must map this logical ordering onto the verified host phases in its contract task. Cross-phase requests use explicit queues; they must not mutate future-phase state invisibly.

## Network boundaries

Power, fluid, rail, road, waterway and circuit graphs share stable node identity and topology revision conventions. They do not share one generic solver. Each graph owns its domain constraints: rail exclusivity differs from power allocation, and a waterway's physical depth differs from a road's cost.

Graph rebuilds are incremental and resumable. A reader can use only a committed graph revision. A route referencing a stale revision is checked at its next safe planning boundary. Destroyed nodes invalidate reservations immediately; this does not remove their former contents without recovery accounting.

## Transfer sequence

```mermaid
sequenceDiagram
    participant C as Colony planner
    participant T as Transport service
    participant L as Goods ledger
    participant G as Gate service
    participant D as Destination depot
    C->>T: Request exact shipment
    T->>L: Reserve source goods
    T->>D: Reserve capacity and validate access
    T->>G: Request transfer with receipt key
    G->>L: Commit departure into manifest custody
    L-->>G: Departure receipt
    G->>D: Revalidate destination admission
    alt Destination accepts
        G->>L: Commit manifest into destination custody
        L-->>G: Arrival receipt
    else Destination blocked
        G->>L: Retain manifest in Held state
    end
    G-->>T: Current transfer phase and receipts
    T-->>C: Delivery progress and next leg
    C->>G: Retry after disconnect
    G-->>C: Same committed receipt
```

## Boundedness and isolation

All user- or mod-supplied lists have admission limits checked before allocation. Network queries are paged. Circuit work, path searches, topology rebuilds and background batches have separate counters and budgets so one saturated domain cannot masquerade as completed simulation.

A domain transaction may reserve work across systems but only the canonical transaction owner commits resources. Feature-specific caches are disposable and reconstructed from authoritative records; IDs, ordering cursors, outstanding commitments and solver frontiers are not disposable.

## Client integration

Extend the existing settlement and realm drawers rather than adding a competing UI framework. The server sends bounded summaries, selected-entity details and reason references. The client requests more detail on selection. It may preview a route, but only the server can grant a block reservation, debit a lot or accept a contract.

## Background promotion

```mermaid
flowchart LR
    A[Background region] --> B{Consequential event due?}
    B -->|No| C[Bounded equivalent batch]
    B -->|Yes| D[Promote affected region]
    D --> E[Run detailed actors and environment]
    E --> F[Commit outcomes and obligations]
    C --> F
    F --> G[Reevaluate safe detail tier]
```

Promotion is spatially bounded where possible, but never drops a named participant to satisfy a quota. Capacity exhaustion defers with recorded backlog and visible diagnostics; qualification fails if the backlog does not recover.
