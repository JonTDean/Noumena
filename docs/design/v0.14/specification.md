# v0.14 gameplay specification

Parent: [overview](README.md). Shared authority: [principles](../expansion/principles.md), [contracts](../expansion/contracts.md).

## N14-01 — Industrial production

Purpose: replace repetitive manual steps with infrastructure that introduces resource, energy, labour, and throughput decisions.

A machine definition declares footprint, access cells, installation recipe, permitted production recipes, energy demand, required operator skill, input/output ports, buffers, maintenance interval, and repair materials. Construction creates an uncommissioned entity; commissioning validates access, resources, connections, and safety controls. It never grants contents.

An order follows the existing reservation and escrow service. Inputs are secured before work starts. Operating fuel and energy are charged as used. Outputs appear once, after the final work transaction, and retain production provenance. Full output storage blocks completion without repeatedly charging completed work or generating discarded copies.

Machine states include uncommissioned, ready, waiting-input, waiting-power, waiting-operator, working, output-blocked, maintenance-due, broken, and deconstructing. A waiting machine cannot accrue production. A powered autonomous assembler does not invent operator labour; recipes explicitly state whether continuous labour, setup labour, or no labour is needed.

Manual and automated versions use the same recipe definitions with different station capabilities. v0.13 medical and ritual supplies remain obtainable manually.

## N14-02 — Power, heat, and chemistry

Power networks conserve supplied energy against consumer work, storage change, and authored losses. Priority determines allocation during shortage; stable entity order breaks ties. Consumers receive an explicit grant and may perform only the corresponding work. Storage has charge/discharge limits and cannot simultaneously profit from both directions.

Generation families: mechanical/waterwheel, wind, steam fuel, hydro, solar, combustion fuel, and nuclear. Hydro output depends on actual permitted water transfer and head; a stopped or empty channel provides none. Fuel generators consume identifiable fuel. Solar uses world daylight/weather. Nuclear chains include fuel preparation, operation, spent fuel custody, shielding, and recovery after damage; no orbital prerequisite exists.

Fluids use typed network inventories with volume, temperature band, contamination, and capacity. Pipes belong to a network with compatible connection rules. Different fluids cannot silently overwrite each other. Emptying a contaminated network produces a recorded waste destination, not deletion. Refining has fixed input/output coefficients; recipe operation stops when any required output lacks capacity.

Heat is a bounded gameplay quantity, not a molecular solver. Heat exchange and cooling consume or transfer authored quantities and have an explanation in the network inspector.

## N14-03 — Factory logistics

Belts, inserters, splitters, containers, and warehouses move real lots through the custody service. Segments expose bounded capacity. An inserter reserves destination capacity before pickup. If the destination changes while carrying, it retains custody and attempts its configured return/overflow destination; it does not drop an inaccessible invisible stack.

Filters use definition IDs and optionally quality/freshness ranges. A splitter uses stable round-robin distribution among available outputs; blocked outputs are skipped without losing fairness state on save. Stock targets consider available plus incoming-reserved quantity, preventing duplicate replenishment orders.

Belts may split or merge equivalent lots. Lots with incompatible ownership, freshness, quality, or provenance constraints remain distinct. Cosmetic rendering can interpolate movement but cannot author inventory.

## N14-04 — Control networks

Sensors read committed snapshots of quantities, power, occupancy, temperature, or route state. Circuits evaluate bounded integer signals once per control interval. Outputs take effect in the next eligible simulation step; there is no unbounded same-tick recursive evaluation.

Supported devices: threshold switch, arithmetic combinator, comparison combinator, latch, timer, alarm, and actuator output. Authoring rejects invalid references and unsupported operations. Overflow produces a visible fault rather than wraparound. Loops carry previous-step values and therefore converge or oscillate only over simulation time, never by blocking the server.

Each network has a declared evaluation quota and saved cursor. Saturated networks show a throttled state; command processing and emergency manual control remain responsive. Player-issued commands take priority over automation until their explicit override expires or is cancelled.

## N14-05 — Blueprints and drones

A blueprint contains definitions, relative positions, orientations, connections, and permitted policy defaults. It excludes existing items, identities, ownership grants, learned technology, and live reservations. Placement produces ghosts and a bill of materials. Construction uses the normal jobs and accounting path.

Logistics and construction drones are maintained machines with energy, cargo capacity, service radius, and repair requirements. They reserve cargo and destinations like pawns. A drone losing power lands or stalls according to its navigation rules, retaining cargo. Destruction creates accounted salvage and recoverable cargo; it never completes its delivery afterward.

Copying a blueprint cannot copy another colony's storage permissions or secret definition data. Missing content produces a placement report naming unresolved definitions.

## N14-06 — Roads and rail

Road cost depends on surface, grade, vehicle footprint, and permission. Vehicles have seats, cargo capacity, driver requirements, fuel/energy, condition, speed, and permitted terrain. Vehicles cannot teleport across blocked tiles to meet a timetable.

Rail uses explicit tracks, junctions, signals, stops, and occupied/reserved blocks. A train reserves a safe path through its next conflict zone before entering. Its tail, not its front, releases occupied blocks. Red signals stop a train within a validated stopping distance. Track removal under an occupied or committed segment is rejected with the occupying train identified; the player can stop and reroute or tow it first.

Station loading reserves both goods and wagon capacity. A departure condition is a named combination of minimum load, no more eligible cargo, scheduled time, and maximum wait. Exceeding a schedule does not bypass safe occupancy. Route editing applies at the next safe stop unless the current reservation can be explicitly replaced atomically.

## N14-07 — Boats and waterways

A boat route requires connected navigable water, sufficient depth for draft, sufficient width, accessible docks, and compatible locks. v0.12 supplies the water topology; transport consumes it rather than maintaining a second cosmetic water map.

A lock reserves its chamber for one movement, closes gates, exchanges recorded water, verifies safe level, then opens the exit. Normal and automated lock commands obey interlocks and reject opening both gates against unsafe head. A separate authorised `EmergencyBreachLock` command explicitly previews the hydraulic hazard and can override the interlock. It changes the actual gates and flow, preserving occupant and cargo identities through the resulting flood and damage rules; it never deletes a boat to make the operation possible. Low water can strand a boat and delay a contract. It cannot erase passengers or cargo.

Bridges declare clearance. Boats must not pass through insufficient clearance. Dock destruction leaves boats and cargo in a recoverable state and invalidates future loading reservations.

## N14-08 — Cross-world freight

A service combines route legs and transfer depots. A shipment has source, owner, exact lots or reserved quantities, recipient, route, deadlines, and custody receipts. Gate transfer uses v0.11's atomic travel service. A world ID and entity reference are carried through each leg.

The transfer service first reserves destination capacity and validates access. Before departure, rejection leaves source custody unchanged. Departure atomically moves the identified actors and lots into persisted travel-manifest custody. Arrival is a separate idempotent commit moving that same manifest into destination custody. If access or admission fails after departure, the manifest enters Held; it never reappears at the source automatically. An authorised return is another idempotent custody commit. Every phase has its own receipt linked to the stable transfer ID. No speculative copy exists at either endpoint. This follows shared contract C-06.

Passengers carry their actual inventory, health, legal access, family references, and identity. A journey is not represented only by a population counter.

## N14-09 — Regional economy

Foreign settlements have authored starting stores, production capabilities, consumption, and transport access. Trade offers reserve available stock when accepted; offer expiry releases reservations. Prices are derived from base value, local available stock relative to target, quality, reputation adjustment, and transport cost. The initial formula is bounded and inspectable; no invisible omniscient market grants stock.

Barter and currency settlement share the same ledger. Currency issuance is an explicit scenario/faction event with provenance. A contract specifies commodity, quantity, quality floor, destination, due tick, reward, deposit, and default terms. Delivered goods count only after the recipient accepts custody. Partial deliveries remain visible and never pay twice.

Contracts can be renegotiated after disasters. Failure applies authored reputation/deposit consequences, not a hidden instant declaration of war.

## N14-10 — Diplomacy and conflict

Relations combine treaties, access grants, outstanding claims, witnessed grievances, trade history, and authored faction preferences. A treaty names parties, scope, start/end tick, obligations, termination terms, and authorised signatories. A colony member's personal loyalty does not grant treaty authority.

Conflict uses real actors, equipment, ammunition, terrain, line of sight, cover, armour, morale, health, and retreat paths. Weapons consume ammunition or energy. Injuries feed v0.13 care. Captured actors retain identity and possessions under explicit custody. Recruitment is a process with a player-accepted outcome, not a direct deletion-and-respawn.

Sieges target meaningful assets or objectives. Destruction affects the same buildings and lots used by the economy. Peace defines access, restitution, prisoner return, and unresolved claims. An authorised attack order remains executable despite disagreement, with visible consequences.

## N14-11 — Exploration and anomalies

Sites are generated from bounded templates and world traits. Each has entry conditions, discoverable clues, resources, hazards, inhabitants, interactions, possible outcomes, and persistence. Revisiting cannot reroll unclaimed rewards into duplicates.

Artifacts and anomalies use original Noumena definitions. Each anomaly family supplies warnings, investigation actions, containment conditions, escalation triggers, counters, resolution options, and aftermath. Investigation consumes work and supplies. Knowledge is an explicit discoverable fact rather than a universal unlock on first render.

Severity is a world setting recorded with the campaign. Disabling a family prevents new generation; it does not silently delete active entities, held items, or obligations. Existing encounters receive a documented resolution option.

## N14-12 — Background continuity

Named pawns, domestic animals, vehicles, goods, buildings, contracts, and deadlines remain exact in background worlds. Production may batch equivalent work only when inputs, output capacity, energy, labour, maintenance, and intervening events permit it. A batch stops at the earliest relevant deadline or topology change.

Floods, attacks, childbirth, clinical treatment, and destructive anomalies promote the affected region to sufficient detail. Repeated focus changes cannot reset cooldowns, erase queues, avoid losses, or increase yields. The acceptance requirement is deterministic replay for the same detail schedule plus conserved state across schedules, not an unsupported claim that different approximations produce identical histories.
