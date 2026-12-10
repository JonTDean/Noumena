# Cross-version contracts and interaction boundaries

Status: proposed requirements, not new exported APIs. Concrete extension names are frozen by the
future integrator against its actual baseline. Existing types remain compatibility inputs, not proof
that every new consumer already exists. See [principles](principles.md) and [decisions](decisions.md).

## C-01 — Authority and identity

Reuse host EntityId and explicit colony/world references. A reference includes sufficient world
context to avoid treating two world-local IDs as one person. Never correlate by display name.
Authoritative component owners publish revisioned queries; consumers request changes through commands.

| Owner | Writes | Consumers |
|---|---|---|
| People | Identity, age, skills, memories, affiliations, health, capabilities | Jobs, UI, combat, travel, institutions |
| Places | Buildings, room topology, access, environment | Households, jobs, utilities, navigation |
| Economy | Lots, containers, reservations, orders, receipts | Pawn work, machines, trade, transit, UI |
| World | Terrain, water, ecology, location and world topology | Places, extraction, navigation, events |
| Realm | Factions, treaties, transfer journeys and world references | Permissions, markets, travel, conflict |
| Host/server | Sessions, authorised actor, command order, atomic commitment | Every rule and client projection |

Legacy PW01 and other records become views with transactional write adapters. A write is interpreted
relative to the projected revision and maps only represented fields. Preserve newer fields unknown to
that layout. Reject stale or unrepresentable writes with a concrete diagnostic. Adapters participate
in the same command ordering as modern consumers; no hidden second tick or independent writable copy.

## C-02 — Command lifecycle

```mermaid
sequenceDiagram
    actor Player
    participant Client
    participant Server
    participant Rules
    participant Store
    Player->>Client: Issue action
    Client->>Server: Session request ID and intent
    Server->>Server: Authorise and deduplicate
    Server->>Rules: Ordered validated command
    Rules->>Store: Read revisions and plan effects
    Store-->>Rules: Commit or conflict
    Rules-->>Server: Applied or rejected with reason
    Server-->>Client: Acknowledgement and updated projection
    Client-->>Player: Outcome and next useful action
```

A retried request returns its existing committed result, not a second effect. Old requests outside
retained history fail explicitly. Schema validation bounds counts before allocation. The server derives
ownership from session state rather than trusting an actor ID in a payload. Unknown sessions fail
closed. Projections cannot acknowledge work before authoritative commitment.

## C-03 — Goods and work

A lot has definition, quantity, quality/freshness where applicable, revision and one location. Location
is ground, container, carrier, escrow, vehicle or in-flight manifest. Ownership and custody are distinct:
a trader carrying another colony's goods does not gain permission to consume them.

```mermaid
stateDiagram-v2
    [*] --> Available
    Available --> Reserved: Feasible authorised demand
    Reserved --> InTransit: Carrier and destination secured
    InTransit --> Escrow: Delivered to job
    Escrow --> Consumed: Transformation commits
    Consumed --> Output: Recipe output created
    Output --> Available: Destination capacity commits
    Reserved --> Available: Cancel before consumption
    Escrow --> Available: Release unspent inputs
    InTransit --> Recovery: Route or carrier lost
    Recovery --> Available: Drop salvage or return commits
```

Every recipe specifies inputs, outputs, work, labour capability, station, operating power/fuel, waste
and unlock requirements. Output capacity is secured before irreversible completion. Partial stack
splits preserve total quantity and quality semantics. Reservation expiry releases capacity without
refunding already spent resources. Recipe completion, cancellation and destruction are mutually
exclusive committed outcomes, each with a receipt.

Quantities balance by definition and declared transformations. Deposits, biomass, explicit starting
kits and authored event rewards are sources with provenance, not untracked creation exceptions.

## C-04 — Facts, decisions and social consequences

Events carry stable event identity, tick, producer, participants, location and typed payload. Consumer
watermarks make processing exactly once across save/resume. Witness rules determine knowledge. A fact
can have different appraisals for different people while the underlying occurrence remains identical.

| Trigger | Producer → consumer | Change | Failure/recovery | Player evidence |
|---|---|---|---|---|
| Care completes | Health → social | Gratitude/trust memory for participants | No caregiver means no invented social credit | Treatment history and relationship reason |
| Meal shortage | Economy → needs → autonomy | Hunger urgency and feasible food candidates | Show inaccessible stock separately from absent stock | Food forecast and job reason |
| Festival scheduled | Institution → places/economy/jobs | Venue, time and permitted goods reservations | Propose smaller/postponed event; no free supplies | Event requirements and unmet conditions |
| House floods | Water → places → health/jobs | Access, shelter, exposure and evacuation candidates | Explicit orders persist unless impossible | Flood overlay and affected-resident list |
| Convoy attacked | Combat → transit/economy → realm | Custody recovery, casualties, grievance | Salvage/return/claim; no duplicate payment | Cargo ledger and diplomatic incident |
| Implant installed | Care → capabilities → jobs | Biological/mechanical capacity changes | Failed procedure consumes actual costs and records harm | Clinical record and capability comparison |
| Anomaly observed | World → knowledge/research | Witness knowledge and investigable lead | Unknown phenomena remain unknown to unwitnessing pawns | Discovery journal with provenance |

## C-05 — Water, utilities and topology

World water owns volume. Utility intakes reserve and transfer water rather than copying it into a
second infinite reservoir. Return flow restores accounted volume and relevant contamination state.
Topology revisions invalidate pending plans when a wall, dam, floor, gate or sluice changes. Persist
solver frontiers and tie-break state. Do not commit flow across a closed portal or above a sill without
sufficient head. Artificial pumping consumes energy and explicitly moves water against gravity.

Plants consume water through recorded sinks; sanitation returns wastewater through recorded outputs.
Boat navigation consumes the water system's depth/connectivity view and reserves canal locks; it does
not rewrite water topology to force a route. Large topology rebuilds expose progress and bounded queues.

## C-06 — World transfers and background work

A manifest identifies people, lots, vehicles if supported, origin, destination, capacities, revisions,
permissions and transfer state. Reserve both departure and arrival before removing accessible origin
custody. An in-flight manifest is itself authoritative custody. Disconnecting neither cancels nor repeats
it. Invalid destinations leave a recoverable manifest, not an absent pawn.

```mermaid
flowchart LR
    O[Origin custody] --> R[Reserve arrival and cost]
    R --> M[Committed in-flight manifest]
    M --> A{Arrival valid?}
    A -->|Yes| D[Destination custody]
    A -->|No| H[Held with recovery reason]
    H --> D
    H --> O
```

Background batching uses the same accounting constraints. Consequential events promote affected
regions; anonymous ecology can remain coarse. Focus changes preserve last-processed ticks, queued
obligations and manifests. A focus-switch test repeatedly changes worlds and verifies no extra output,
reset illness, evaded casualty or duplicated traveller.

## C-07 — Proposed capability families

| Capability | Minimum public surface | Introduced/deepened |
|---|---|---|
| Identity/agency | Stable references, explicit orders, action reasons, bounded roster queries | 0.11/0.13 |
| Goods/work | Definition lots, custody, reservations, orders, receipts | 0.11/0.14 |
| Places/water | Topology revisions, room/environment queries, utility requests | 0.12 |
| Biology/care | Age epochs, anatomy, conditions, treatments, adaptation definitions | 0.12/0.13 |
| Society | Facts, directed edges, durable ties, institutions, delegated permissions | 0.13 |
| Abilities | Definition prerequisites, target validation, costs, counters, effects | 0.13 |
| Networks | Nodes, bounded signals, routes, blocks, schedules, manifests | 0.14 |
| Campaign | Ambition definitions, progress queries, scenario rules, tutorial hooks | 0.15 |

All definitions are namespaced. IDs are stable across saves; runtime registry handles are resolved
from admitted packages rather than persisted as universal identifiers. Unknown required definitions
fail with actionable package diagnostics; never replace missing medical/recipe semantics silently.

## C-08 — Compatibility and schema rules

Game, mod API, save container, network protocol and package state schema are independent. Do not
assign an integer simply because the gameplay roadmap increments. Prefer additive API 1.x capabilities
while retaining 1.0 adapters. New incompatible wire messages require handshake version changes and
clear rejection before world state exchange. Save v8's opaque component storage is preferred where
sufficient; component schema changes still require migrations.

Migrations preserve original bytes and validate identities, references, quantities and ownership before
commit. Known mirrors are reconciled once; unmatched independent records remain independent. Do not
merge residents by name. Known abstract populations can receive deterministic identities only when
schema provenance establishes they are distinct residents; record unknown history as unknown.
Contradictory or ambiguous ownership produces an actionable recovery report, not guessed deletion.

Cross-version validation compares preserved semantic facts and valid new defaults. Same-version
resume checks compare deterministic continuation hashes. These are different claims.

## C-09 — Future performance qualification

Proposed integrated fixture: 1,000 pawns; 10,000 animals; 50,000 plants; 200 events; four background
worlds; 250 households; 500 rooms; 100 workshops; 50 running machines; 30 operating vehicles;
10,000 lots; 20,000 active social edges; 2,000 logistics segments; 256 circuit nodes; 64 water devices;
a 256×256-cell active water fixture. Include active clinical work, abilities and transfers.

Targets: normal reference run ≥180 TPS; 100-attacker stress ≥60 TPS; eight-client scenario ≥120 TPS
and existing 256 kbit/s/client target; minimum-spec workload ≥60 TPS; default view ≥60 FPS; startup
≤5 s; full-save cold/warm load ≤10/3 s. These are targets, not measured results.

Record completed work, oldest queue age, backlog growth, memory, active subsystem counts, scenario
seed, package hashes, exact SHA and hardware. A stable TPS with unbounded deferred work fails. Existing
small/model benchmarks remain regressions, never substitutes for integrated acceptance. Do not edit
runtime budget configuration during this documentation task.
