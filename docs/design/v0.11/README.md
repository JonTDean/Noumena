# v0.11 — Connected Simulation

Status: **planned**. This is a documentation deliverable, not gameplay qualification.

The player must be able to follow one resident and one physical item through work, social life,
combat, storage, trade, and gate travel without either becoming a separate model's copy.
v0.11 makes existing feature categories operate together before later versions deepen them.

## Reading order

1. [Shared roadmap](../expansion/README.md), [principles](../expansion/principles.md), and [baseline](../expansion/baseline.md).
2. [Specification](specification.md): intended behaviour and requirement identifiers.
3. [Architecture](architecture.md), [interfaces](interfaces.md), [lifecycles](lifecycles.md).
4. [Interactions](interactions.md), [workflows](workflows.md), [UI](ui.md).
5. [Content](content.md), [compatibility](compatibility.md), [validation](validation.md).
6. [Delivery](delivery.md), [future workplan](../plans/2026-12-09-v0.11.md), [version expectations](../../versions/v0.11.md).

## Entry and exit

Entry is a freshly pinned integration baseline containing the retained v0.4–v0.10 work.
Do not reset the active agent's branch to an older pawn implementation.
Exit is an integrated twelve-resident scenario with real resources, commands, injuries,
social reactions, travel, and deterministic save/resume through actual server execution.
Standalone SettlementEngine tests remain valuable unit evidence, but cannot establish this exit.

## Responsibilities

Integrator owns common identity, SDK, migration, phase ordering, and acknowledgements.
People owns social and care adapters; Places owns buildings and room references;
Economy owns lots, reservations, recipes, and custody. Client work follows the same domain ownership.
No lane may introduce a second authority to avoid agreeing on an interface.

## Diagram key

A solid arrow means data or control flow, not a claim that the connection currently exists.
State diagrams describe proposed target behaviour. All performance numbers are proposed targets.
