# v0.12 architecture

## Physical dependencies

```mermaid
flowchart TD
    G[World generation and deposits] --> T[Terrain and water topology]
    C[Calendar and weather] --> W[Water ledger and solver]
    T --> W
    W --> S[Soil and irrigation]
    S --> P[Plants and harvest]
    P --> F[Food processing and storage]
    F --> N[Resident and animal needs]
    T --> B[Buildings and rooms]
    B --> E[Heat light shelter sanitation]
    E --> N
    N --> H[Health and care]
    H --> J[Work capability]
    J --> B
    J --> F
```

## Authority map

Terrain and liquid storage remain in their existing headless engine areas.
Base definitions and rules implement buildings, crops, care, and utility devices through public interfaces.
A UI overlay reads the same region and utility records used by simulation.
Do not implement a client-only flood preview as authoritative water movement.

| State | Owner | Consumers |
|---|---|---|
| Terrain material/topology | World and construction commit | Water, rooms, navigation, extraction |
| Water volume | Liquid/utility transaction | Irrigation, drinking, pumps, navigation |
| Soil moisture | Environment rule | Crops, biome suitability |
| Plant/animal life | Ecology components | Farming, hunting, husbandry |
| Room environment | Places/environment | Needs, health, production |
| Wounds/conditions | Canonical health | Care, work, combat, UI |
| Food freshness | Goods lifecycle | Meals, waste, storage planning |

## Hydrology pipeline

```mermaid
flowchart LR
    D[Dirty terrain or source change] --> R[Revisioned discovery queue]
    R --> B[Basin and portal graph]
    B --> P[Budgeted transfer plans]
    P --> V{Topology still current?}
    V -->|Yes| C[Atomic volume commit]
    V -->|No| R
    C --> L[Ledger and downstream invalidation]
    L --> S[Sleep only when stable]
```

Discovery must include relevant unviewed persistent neighbours, not merely the visible camera area.
Portals retain sill elevations and barrier state. A portal's endpoints being in one graph is not enough
to authorise flow; head and reachability guards still apply.
All plans read a consistent snapshot; the apply stage checks revisions before committing.
Chunk iteration order is normalised so partitioning does not become a physical force.

## Multi-rate updates

Direct commands remain responsive each tick. Weather, plants, freshness, and exposure can use scheduled
deadlines with elapsed-time accumulation. Hydraulic budgets cap work but preserve queued obligations.
Changing detail tier cannot grant crops a second growth interval or skip treatment elapsed time.
Clinical emergencies and floods promote their affected regions while named lives or infrastructure
need detailed resolution. Sleeping a region requires absence of pending consequential changes.

## Derived data

Rooms, basin connectivity, pipe connectivity, and route suitability are revisioned indexes.
Persistent solver progress is authoritative when it affects ordering; it cannot be discarded as a cache.
A load rebuild may recreate adjacency but must restore scheduling/tie-break state before advancing.
