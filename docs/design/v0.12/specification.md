# v0.12 behavioural specification

Stable requirement identifiers `SS-01`–`SS-14` connect rules to workflows and acceptance.
Defaults are proposed authored values; measured results belong to later qualification evidence.

## SS-01 — Deposits and extraction

A deposit declares material, grade or yield, remaining quantity, extraction work, required capability,
and terrain consequences. Prospecting reveals information; it does not create a deposit.
Mining consumes the actual source and creates its authored lots through v0.11 accounting.
Exhaustion changes yield availability and visible terrain consistently. Modded ores use definitions.
Deposits must support useful downstream chains, including resources consumed by v0.14 industry.
Acceptance: mine a finite deposit to exhaustion, save midway, and obtain the same total yield.

## SS-02 — Biomes and geography

Retain ocean, beach, grassland, forest, desert, tundra, and mountain. Add wetland, savanna, boreal,
and volcanic regions with distinct vegetation, wildlife, water access, temperatures, and hazards.
Biome assignment derives from world generation and word-shaped world traits, not camera location.
An old generated chunk retains its persisted terrain; a content update cannot silently regenerate it.
Regional transitions may mix populations, but each definition states suitability constraints.
Acceptance: three climate campaigns require different food, insulation, water, and storage decisions.

## SS-03 — Seasons, weather, and exposure

Use the shared calendar: 30 days per season, 120 per year. Weather is deterministic from saved
world state and seed; changing game speed cannot reroll storms.
Outdoor temperature, shelter, wetness, clothing, and activity feed heat/cold exposure.
Rain and snow add accounted water; thaw transfers stored snow water rather than inventing rain.
Drought reduces replenishment and plant suitability; it cannot silently delete all stored reservoir water.
Weather warnings expose observed conditions and forecasts with uncertainty, not omniscient certainty.
Acceptance: paused weather does not advance, and a saved storm resumes its remaining course.

## SS-04 — Farming and soil

A grow zone assigns an admitted crop to suitable cells; workers sow only when seeds and access exist.
Growth depends on calendar time, temperature, moisture, fertility, and live plant state.
Plants cannot mature merely because a player returns focus to a world.
Harvest consumes or changes a mature source and yields crop-specific goods and optional seed recovery.
Irrigation consumes supplied water and changes soil moisture through an explicit transfer.
Crop failure leaves declared residue or waste, not full food yields.
Acceptance: irrigation improves a dry plot while drawing the matching water quantity from supply.

## SS-05 — Hunting, fishing, and husbandry

Wild animals and fish populations supply harvestable biomass through authored sustainable/reproductive rules.
Domestic animals retain identity, ownership, age, health, feeding, shelter, and reproductive state.
Taming reserves an actual animal and attempts an authored interaction; it does not spawn a copy.
Milk, eggs, and wool accrue according to species, nutrition, life stage, and collection interval.
Butchery consumes a corpse once, produces specified goods, and preserves provenance for social rules.
Animal handling and pack work use job and capacity contracts; animals cannot carry infinite cargo.
Acceptance: an unfed herd cannot produce uninterrupted products while aggregate animal counts remain unchanged.

## SS-06 — Food and storage

Meals declare ingredients, nutrition, spoilage, preparation capability, and optional dietary tags.
Meal selection considers accessible supply and preferences; valid explicit orders retain precedence.
Preservation transforms ingredients and consumes fuel, salt, labour, or other declared inputs.
Cold storage slows spoilage according to authored rules while consuming its operating resources.
When cooling fails, accumulated freshness resumes correctly; repeated loading cannot reset spoilage.
Spoiled goods become accounted waste through one conversion, and ordinary meal planning avoids them.
Acceptance: a pantry feeds the actual residents and stock falls by the corresponding consumption.

## SS-07 — Multilevel homes and rooms

Buildings have footprints, support/access requirements, construction materials, condition, and uses.
Walls, roofs, floors, stairs, doors, and windows alter topology and environmental exchange.
Room discovery follows actual enclosure and traversable connections across levels.
A room assignment does not fabricate furniture; beds, tables, lamps, and stoves are separate usable entities.
Occupants need a reachable access point; permissions apply to navigation and storage.
Changes to a wall or door invalidate affected room calculations incrementally.
Acceptance: opening a wall changes enclosure and heat loss; restoring it restores the correct room.

## SS-08 — Habitability and utilities

Shelter, temperature, light, noise, cleanliness, privacy, and crowding affect sleep, comfort, health,
and later social appraisals. Each effect must have inspectable contributing values.
Heating consumes fuel or energy; a disconnected heater cannot operate from its sprite alone.
Lighting and ventilation use their authored capabilities and exchange rules.
Sanitation separates clean supply, wastewater, and contamination; treating water consumes work/resources.
A household can share facilities through access policy without transferring ownership of everything nearby.
Acceptance: supplied heating improves a room and consumes fuel; a blocked flue or power loss explains failure.

## SS-09 — Water representation

Use integer water volume and persisted topology. Basins and portals describe connected terrain,
barrier elevations, open sluices, and reachable transfers. Pipe storage is separate but accounted.
Every transfer checks source volume, destination capacity, and current topology revision.
Closed-system volume is exact. Open-system changes have named precipitation, evaporation,
consumption, generation, or boundary-discharge ledger entries.
No global redistribution may teleport water through a dry barrier or unopened portal.
Acceptance: a sealed raised basin does not feed a lower disconnected basin without a valid route.

## SS-10 — Stable levelling and bounded work

Replace the accepted v0.1 staircase/puddle limitation with convergent connected-body behaviour.
Use a persistent basin/portal work graph and budgeted finite-volume transfer planning.
Tie-breaking and remainder assignment are deterministic and persisted, not tied to container iteration.
A stable finite terrain domain with no changing sources converges; it does not oscillate forever.
Discovery, split/merge analysis, transfer planning, and sleeping each have bounded work queues.
Large bodies may require multiple ticks; backlog progress and oldest pending work remain measurable.
Topology changes invalidate stale plans before commitment. Saving preserves discovery and solver cursors.
Acceptance: flat staircases and two-/three-unit puddles converge within named finite fixture bounds;
changing chunk traversal order for the same domain does not change the settled result.

## SS-11 — Dams, reservoirs, canals, and locks

Dams are built barriers with material and condition; sluices control an actual portal.
Spillways route overflow at their declared elevation. Reservoir capacity derives from terrain and walls.
A breach removes or changes a barrier and propagates accounted flow; damage is not a cosmetic event.
Canals are excavated channels. Locks have chambers, gates, fill/drain paths, occupancy, and transition states.
Interlock opposing gates to prevent an invalid simultaneous-open command; explain physical constraints.
An authorised player can deliberately breach a dam with visible risk; danger alone is not a refusal.
Acceptance: fill a reservoir, release controlled flow, breach it, and reconcile all retained/discharged water.

## SS-12 — Pumps, wells, pipes, irrigation, and sanitation

Pumps transfer real water at bounded capacity and head/lift, consuming their declared power or labour.
Wells draw from authored finite or replenishing groundwater stores with explicit replenishment accounting.
Pipes, tanks, valves, outlets, and treatment stations form networks with capacities and contamination state.
Irrigation delivers water to soil; drinking and processing consume it; wastewater carries declared outputs.
Disconnected or blocked devices expose unmet prerequisites. No implicit infinite source is permitted outside
clearly labelled creative/scenario fixtures.
Acceptance: power loss stops an electric pump while stored tank water remains available until consumed.

## SS-13 — Ordinary medicine

Anatomy declares body regions and capacities. Wounds can cause bleeding, pain, mobility loss, infection,
and work impairment. Disease transmission follows authored routes and exposure, not arbitrary global damage.
Care reserves caregiver time, reachable patient, supplies, and an appropriate place.
Treatment changes an actual condition, consumes supplies at its declared stage, and records prognosis.
Death releases control/jobs and leaves physical possessions and a corpse with durable identity references.
Prosthetics and advanced surgery extend this foundation in v0.13.
Acceptance: treating an injured miner changes the same person's mobility and subsequent work capacity.

## SS-14 — Maintenance, salvage, and recovery

Use, weather, floods, and damage can reduce condition through explicit rules.
Repair consumes matching materials and work; it cannot exceed a definition's restored-condition limit.
Deconstruction returns authored salvage, not the complete original cost after prior consumption/wear.
Corpse handling, graves, waste removal, and cleanup use ordinary jobs and access constraints.
Disaster recovery preserves surviving ownership and lots; a destroyed building cannot erase stored goods
without a recorded loss or salvage transformation.
Acceptance: flood, repair, demolish, and rebuild an occupied facility without duplicating goods or residents.
