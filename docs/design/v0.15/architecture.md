# v0.15 architecture and data flow

## Composition rather than a second simulation

Campaign systems observe canonical state and issue ordinary commands. They do not reimplement production, combat, social life or travel. A lesson about a pump uses the same pump, placement rules and power accounting as free play.

```mermaid
flowchart TD
    A[Canonical simulation records and facts] --> B[Bounded query projections]
    A --> C[Ambition and tutorial observers]
    B --> D[Dashboards codex and alerts]
    C --> D
    D --> E[Player chooses ordinary command]
    E --> F[Existing server authority]
    F --> A
    C --> G[Milestone receipt]
    G --> H[Accounted reward or recognition]
    H --> A
```

## Ownership map

| Concern | Authoritative owner | Non-authoritative presentation |
|---|---|---|
| Research and unlocks | Colony research records | Tech tree layout and previews |
| Ambition progress | Versioned observer state and receipts | Journal ordering and celebration |
| Scenario initial state | Admitted manifest and initialisation transaction | Start-menu preview |
| Tutorial progress | Saved lesson state where needed | Highlights, focus and instructional timing |
| Dashboard data | Existing domain projections | Sorting, filters and chart rendering |
| Forecast | Derived result with source revision and assumptions | Estimated trend visualization |
| Settings | Saved server/world policy or local preferences | Controls and explanatory copy |
| Authoring package | Package schema and admission pipeline | Editor forms and previews |

## Observer processing

Ambition and tutorial observers consume stable facts or bounded snapshots. Each saves its last processed watermark and any partial milestone accumulator. Out-of-order network delivery cannot alter authoritative progress because the server owns observation. Event replay after load is idempotent.

Continuous objectives sample the simulation calendar, not render frames. A prosperity requirement for a season must cover the required tick interval. Pausing the game or disconnecting a client neither completes nor resets it.

## Progression graph

Research prerequisites, obtainable resources, station capabilities and discovery conditions are separate graph edges with typed meanings. Validation checks both the research DAG and the broader acquisition graph. A DAG can still be impossible when every input is inaccessible; both checks are required.

A content catalog index supports reverse queries: “What uses this item?”, “What unlocks this building?”, “What prevents this project?” These are derived indexes rebuilt from admitted definitions and saved unlock state.

## Dashboard query boundaries

Queries are paged, revisioned and scoped to session rights. A selected entity detail query is separate from a colony summary. Large tables use stable cursors rather than repeatedly copying the whole population. Forecasts run within a separate budget and may return “insufficient data” without blocking the simulation.

## Authoring pipeline

```mermaid
flowchart LR
    A[Edit definitions and scenario] --> B[Validate references and constraints]
    B --> C{Valid package?}
    C -->|No| D[Diagnostics linked to fields]
    D --> A
    C -->|Yes| E[Preview isolated seeded world]
    E --> F[Inspect outcomes and counters]
    F --> A
    F --> G[Export ordinary mod package]
    G --> H[Normal package admission]
```

The preview world and active campaign have different session identities and storage roots. Export is local package creation; publishing remains a separate user action and outside this implementation plan's automatic scope.

## Existing integration surfaces

Use the current client menu/HUD and extension mechanisms under `crates/noumena_client/src/menu/pages/title/command/`. Use existing package admission rather than inventing a new content loader. Exact new module paths are proposed in the workplan and must be reconciled against the final qualified v0.14 tree.

## Failure isolation

A broken forecast or missing tutorial target cannot stop the authoritative world. A malformed required content package can block campaign admission, with a specific report. Distinguish these cases: presentation degradation is recoverable; silently dropping game rules is not.
