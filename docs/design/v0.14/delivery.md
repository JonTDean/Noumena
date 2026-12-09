# v0.14 delivery and agent ownership

This is a future execution handoff. The current task creates documentation only.

## Ownership lanes

| Lane | Exclusive scope | Shared-contract dependency |
|---|---|---|
| Integrator | SDK extensions, canonical transaction adapters, scheduler, saves and protocol | Qualified v0.13 baseline |
| Industry | Machines, recipes, utility graphs, circuits, logistics, associated UI | Identity and goods contracts |
| Transport | Road, rail, boats, loading, transfer services, associated UI | Navigation, water, utility interfaces |
| Realm | Contracts, diplomacy, exploration, anomalies, associated UI | People, custody and travel interfaces |
| Qualification | Independent scenarios, client evidence, performance and compatibility | Completed playable slices |

Agents are not alone in the codebase. Each task names exact owned paths before work starts; root registrations and shared codecs remain integrator-owned. No agent may replace another lane's implementation with a private shortcut.

## Dependency graph

```mermaid
flowchart TD
    A[T14-00 baseline and contracts] --> B[T14-01 production]
    A --> C[T14-02 utilities]
    B --> D[T14-03 logistics and circuits]
    C --> D
    D --> E[T14-04 blueprints and drones]
    A --> F[T14-05 road and rail]
    A --> G[T14-06 boats and locks]
    F --> H[T14-07 multimodal gate freight]
    G --> H
    H --> I[T14-08 contracts and diplomacy]
    A --> J[T14-09 conflict and expeditions]
    J --> K[T14-10 anomalies]
    I --> L[T14-11 background and qualification]
    K --> L
    E --> L
```

UI, persistence and mod extension ship with their owning task, not only in T14-11. T14-11 combines evidence and finds cross-domain failures; it is not permission to defer known integration.

## Stage reviews

A review can reject a slice for missing useful work even when its types and tests compile. The reviewer should start from normal player actions and inspect resulting canonical state. Unreachable recipes, permanently blocked routes, phantom foreign inventories and inert controls are release blockers.

## Required handoff per task

- Qualified parent SHA and exact owned paths.
- Consumed/produced interfaces and definition schema versions.
- New and retained regression commands with results.
- Save fixture and interruption scenario.
- UI route and screenshots or reproducible capture procedure.
- Useful-work counters and known performance limits.
- Remaining blockers and the next dependency that may begin.

## Integration order

Commission one useful production chain before adding machinery breadth. Demonstrate one safe road/rail/water route before combining modes. Demonstrate a real delivered contract before broad faction content. Only then qualify the multi-world network and large workload.

## Scope control

Do not add spaceflight or orbital content. Do not remove water transport to fit the schedule. Do not weaken player orders, inventory conservation or real-actor combat to simplify implementation. Changes to these decisions require an explicit scope amendment rather than a hidden workplan edit.

See the [task workplan](../plans/2026-12-09-v0.14.md) for future task-level interfaces and acceptance.
