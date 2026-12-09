# v0.12 acceptance specification

All scenarios below are future evidence requirements. No implementation pass is claimed.

| ID | Scenario | Required result |
|---|---|---|
| SS-A01 | Finite mixed deposits mined through save/resume | Exact material yields, depletion, no duplicate extraction |
| SS-A02 | Twelve residents for 120 days in temperate/desert/tundra | Sustainable food, shelter, water, care using normal commands |
| SS-A03 | Rain, snow, thaw, drought, pause, reload | Deterministic weather and reconciled water source/sink totals |
| SS-A04 | Seed, grow, irrigate, harvest, regrow | Actual seed/water use and single harvest yield |
| SS-A05 | Pantry/cold-store outage and repeated focus switching | Correct consumption, spoilage, and waste conversion |
| SS-A06 | Two-storey home; remove wall, stairs, roof | Correct enclosure/exposure/access and recoverable occupants |
| SS-A07 | Pump/well/tank network under power and head limits | No free water, explicit blocked reasons, conserved transfer |
| SS-A08 | Reservoir fill, release, breach, repair | Physical propagation, source/sink accounting, recoverable settlement |
| SS-A09 | Domestic herd through feed shortage and product collection | Real care demand, bounded production, no duplicate products |
| SS-A10 | Wound/infection care with scarce supplies | Actual condition/capacity changes and single supply consumption |
| SS-A11 | Flood-damaged storage repaired and salvaged | Surviving lots, recorded losses, no repeated salvage |
| SS-A12 | Lock fill/drain and gate interlocks | Physical level guards, conserved chamber volume, safe state recovery |

## Hydraulic fixtures

| Fixture | Perturbation | Required property |
|---|---|---|
| Flat 64×64 closed basin | Staircase depth distribution | Stable level within 4,096 solver ticks |
| Finite shallow basin | Two- and three-unit puddles | Deterministic nonoscillating allocation within 4,096 solver ticks |
| 256×256 basin | Randomised chunk traversal | Same settled volume distribution within 65,536 solver ticks |
| Two basins with sill | Unequal levels below/above sill | No barrier teleport; only reachable permitted transfer |
| Active dam | Split/merge topology during flow | Stale plans rejected; total volume conserved |
| Persistent remote region | Camera moves far away | Flow continues independently of view |
| Discovery mid-flight | Save/load frontier and cursors | Same continuation as uninterrupted schedule |
| Canal lock | Power loss while equalising | Volume/occupancy retained; explicit fault recovery |

Bounds are proposed acceptance defaults for finite, source-free fixtures, not a promise of global
instant convergence in an unbounded changing world. Fixtures must pin domain, terrain, queue budget,
initial state, and comparator. If an algorithm misses them, optimise or bring a documented design
revision; do not silently loosen the test or exclude inconvenient water cells.

## Conservation equation

Final terrain + utility + snow water = initial stored water + declared sources − declared sinks.
Transfers between reservoirs, pipes, snow, and tanks cancel internally. Record irrigation/consumption
conversion explicitly. Evaporation and boundary loss are named sinks, never numerical error allowances.

## Proposed performance evidence

Use the shared integrated reference workload with active crops, animals, room updates, clinical work,
64 water devices, and the 256×256 hydraulic fixture. Target normal integrated 180 TPS and minimum-spec
60 TPS. Report water cells visited, transfers committed, discovery progress, maximum queue age,
processed clinical events, harvests, utility throughput, and peak memory alongside TPS.

## Playable evidence

Record one first-winter workflow, one water-engineering workflow, and one flood recovery workflow
through actual client controls. Include a visible failed action and successful recovery.
All requirements also need deterministic save/resume and permission-safe multiplayer coverage.

## Pinned physical fixtures SS-F01–SS-F03

**SS-F01 water accounting:** start with 1,000 terrain units, an empty 200-unit tank, zero snow,
and no natural source/sink. Pump 100 units into the tank: terrain 900, tank 100. Consume 30 tank units
for declared irrigation: terrain 900, tank 70, recorded sink 30. Return 20 tank units to terrain:
terrain 920, tank 50, sink 30. Save and repeat the return request; totals must remain 920/50/30.
Use a fixture conversion of one utility unit per terrain unit; production conversions require their
own integer remainder tests. A pump rated at ten units per tick cannot transfer eleven.

**SS-F02 hydraulic scheduling:** the finite acceptance fixtures use at most 4,096 graph/transfer
work items per tick, stable lexicographic coordinate ordering, and persisted continuation state.
Run each fixture twice with forward/reverse chunk enumeration but identical simulated domain.
Compare final cell volumes and source/sink ledgers, plus same-schedule continuation hashes after
saving at discovery, planning, and commit boundaries. Dynamic construction uses explicit revision
changes; convergence timing begins after the final edit and source cessation.

**SS-F03 clinical supply:** two injured residents, one caregiver, and one dressing lot.
Two simultaneous treatment requests cannot each reserve the dressing. The accepted treatment uses
it once at its declared use stage; the other plan reports unavailable supplies. Cancel before use
and prove it returns; cancel after use and prove it does not. Injury remains attached to the same
resident through work, treatment, travel, and reload. These are game-rule fixtures, not medical advice.
