# v0.14 content and progression catalog

These are authored starting targets. They define required roles and chains, not measured balance. All content is data-driven and moddable; baseline quantities must be pinned by future acceptance fixtures.

## Production families

| Family | Obtainable inputs | Main outputs | Dependencies / sink |
|---|---|---|---|
| Ironworking | iron ore, fuel | iron, slag | tools, rails, machinery; slag reuse/disposal |
| Steel | iron, carbon fuel | steel | advanced machines, bridges, armour |
| Copperworking | copper ore, fuel | copper, wire | power networks, electronics |
| Bronze/brass | copper with tin or zinc | alloy stock | fittings, tools, machine components |
| Stone and ceramics | stone/clay, heat | blocks, bricks, ceramics | buildings, insulation, containment |
| Timber | timber | planks, charcoal | construction, tools, fuel |
| Textiles | fibres or wool | cloth, workwear | residents, filters, medicine |
| Mechanical parts | metal stock, lubricant | gears, bearings, engines | vehicles, machines, maintenance |
| Electrical parts | copper, insulation, components | motors, controls, batteries | utilities and automation |
| Oil refining | extracted crude, energy | fuel fractions, chemical feedstock | vehicles, chemistry; all outputs need storage |
| Chemicals | minerals, water, feedstock | reagents, fertiliser, medicines | farms, clinics, v0.13 laboratories |
| Nuclear fuel | uranium-bearing material, process inputs | prepared fuel, byproducts | reactor; spent fuel remains accounted |
| Advanced clinical | components, sterile materials, reagents | implants, medical equipment | v0.13 surgery and rehabilitation |
| Arcane industry | discovered materials, known rituals, energy | containment components, instruments | anomaly study and controlled abilities |

Each recipe catalog row must declare station, inputs, outputs, work, energy, operating fuel, labour, skill, required research, byproducts, output capacity, and cancel policy. No recipe may require a material whose only source is its own output chain.

## Machine catalog

Required starter families: drill, furnace, powered furnace, crusher, sawmill, loom, tailoring station, mill, chemical plant, refinery, assembler, laboratory apparatus, pump, cold store, repair bay and decontamination station.

For each family author at least one useful manual or earlier-tech alternative where the progression expects bootstrap production. A factory cannot require its own advanced output merely to build its first machine unless an explicit obtainable seed item exists.

## Transport catalog

| Mode | First use | Required constraints | Improvement path |
|---|---|---|---|
| Handcart | Local heavy hauling | Pawn operator, road access | Larger carts, better roads |
| Motor cart/truck | District freight | Fuel, driver, road width | Capacity, reliability, maintenance |
| Passenger vehicle | Commuting and expeditions | Seats, boarding access | Timetables and coordinated services |
| Locomotive and wagons | Bulk land routes | Rail blocks, power/fuel, stations | Longer trains, specialised wagons |
| Shallow barge | Canal freight | Low draft, docks, tow/propulsion | Capacity versus draft trade-off |
| Powered boat | Longer waterways | Fuel, safe width/depth | Passenger/cargo specialisation |
| Gate service | Inter-world travel | Active gates, permissions, capacity | Scheduled services and transfer depots |

## Six faction identities

These are proposed original design roles, not fixed moral alignments.

| Faction role | Economic identity | Negotiation interest | Conflict pressure |
|---|---|---|---|
| River compact | Food and canal access | Safe waterways and shared repairs | Pollution or blocked navigation |
| Forge league | Metals and manufactured goods | Ore supply and stable contracts | Resource claims and industrial sabotage |
| Hearth federation | Agriculture and settlement aid | Mutual support and migration | Harm to civilians or broken aid promises |
| Archive circles | Research and recovered knowledge | Site access and evidence exchange | Destruction or concealment of discoveries |
| Caravan houses | Trade and transport | Open routes and predictable terms | Seizure of cargo or arbitrary tolls |
| Veil custodians | Anomaly containment and instruments | Safe handling and technical cooperation | Uncontrolled hazards near their settlements |

Individual members still have personal beliefs and interests. Faction role does not prescribe every pawn's morality or relationship.

## Twelve site templates

Abandoned mill; flooded storehouse; collapsed mine; damaged bridge settlement; deserted clinic; caravan wreck; old rail depot; buried archive; overgrown shrine; contaminated spring; sealed laboratory; unstable gate ruin.

Every template supplies at least one noncombat interaction, an exit/withdrawal route, persistent loot state, clue progression, and consequences. Template variants alter inhabitants, resources and hazards while preserving valid navigation and solvable prerequisites.

## Four anomaly families

| Family | Warning | Investigation | Counter / containment | Possible aftermath |
|---|---|---|---|---|
| Resonant field | Instrument pulses and disturbed machinery | Measure frequency and exposure | Tuned dampers, isolation, controlled shutdown | New instrument knowledge or damaged equipment |
| Living growth | Unusual biomass and blocked passages | Sample and identify needs | Resource denial, barriers, managed cultivation | Useful material or ecological repair work |
| Memory echo | Repeated witnessed impressions | Compare records and participant accounts | Grounding ritual, archive reconciliation | Knowledge, relationship reactions, recovery |
| Displaced geometry | Unstable paths and localized spatial shifts | Survey safe anchors | Anchoring devices and restricted routes | New word, altered site access, salvage |

No family requires orbital content. A counter must be discoverable through clues or documented research; surprise costs may exist, but no unknowable mandatory instant-loss trap qualifies as fair acceptance content.

## Progression order

```mermaid
flowchart LR
    A[Manual settlement supply] --> B[Powered processing]
    B --> C[Material handling and control]
    B --> D[Road rail and boat transport]
    C --> E[Advanced manufacturing]
    D --> F[Regional contracts]
    E --> G[Advanced clinical and containment equipment]
    F --> H[Cross-world networks]
    G --> H
    H --> I[Optional v0.15 ambitions]
```

Research creates capability, not free machinery. Every unlock requires a buildable, supplied route into use. The catalog review traces each final item back to renewable inputs, finite deposits, or explicitly authored scenario stock.
