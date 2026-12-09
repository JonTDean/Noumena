# v0.12 delivery and handoff

The current task produces these documents only. The future [workplan](../plans/2026-12-09-v0.12.md)
provides implementation ownership and dependency order.

| Stage | Delivery | Exit experience |
|---|---|---|
| A | Deposits, biome/weather definitions, source/sink contracts | Location affects available survival strategy |
| B | Farming, husbandry, meals, shelter, ordinary care | Twelve residents have a sustainable local loop |
| C | Hydraulic discovery, levelling, persistence | Stable conserved water across chunk boundaries |
| D | Utilities, dams, canals, locks, sanitation | Player engineers and diagnoses real water systems |
| E | Recovery, client workflows, compatibility, scale | Seasonal colony and flood recovery qualified |

Hydrology and ordinary survival can proceed in separate lanes after common terrain/resource contracts
are agreed. Irrigation and sanitation acceptance depend on the real water ledger, not a temporary
infinite-water stub. Water-device UI lands with its device behaviour, not as a v0.15 placeholder.

## Ownership

Integrator: shared schema/registration, migrations, scheduling, evidence and conflict resolution.
Places/Water: rooms, environment, topological liquid model, devices, and associated UI.
Ecology/Survival: deposits, crops, animals, weather adapters, food chains, and associated UI.
People/Care: anatomy foundation, wounds, exposure, treatment, death, and associated UI.
Reviewer: independent conservation, dependency, migration, and playability checks.

## Downstream exports

v0.13 receives real anatomy, treatment supplies, households' physical conditions, and scoped experience facts.
v0.14 receives water topology, navigability/head constraints, lock occupancy interfaces, fuels/materials,
industrial utility foundations, and physical pollution/waste sinks.
v0.15 receives climate-distinct starts, complete survival workflows, codex definitions, and useful metrics.

## Required handoff evidence

Pin source SHA, definitions, generator versions, save fixtures, water ledger receipts, scenario domains,
solver budgets, raw performance samples, UI recordings, and known limitations.
Do not mark a water solver qualified from a screenshot of one settled pond.
Retain accepted old limitation tests as historical fixtures with updated assertions and migration notes.
