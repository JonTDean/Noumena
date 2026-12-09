# v0.5 validation, balance fixtures and qualification

> **2026-12-08 integration:** Read the [active-worktree transition note](integration-2026-12-08.md) before implementation.
> It supersedes the older v0.4-only baseline/API and absent-networking assumptions below.

Companions: [spec](../2026-12-07-v0.5-living-settlements.md), [contracts](contracts.md),
[workplan](../plans/2026-12-07-v0.5-living-settlements.md).
This document defines future checks, not passing results. All checkboxes start unchecked.

## 1. Fixture rules and evidence

Use a deterministic fixture builder in the real server integration test target. Seed 42 for normal
scenarios; repeat determinism scenarios with seeds 7 and 8675309. Entity IDs may differ by fixture,
but event ordering and expected state must not depend on hash-map iteration or rendering frame rate.
Use simulation time; do not sleep in gameplay tests. End-to-end fixtures run actual base rules and
commands, not mocked economic/social outcomes. Pure bounded codec tests can remain unit tests.

Every report includes source SHA, dirty-tree indicator/source digest when exploratory, lockfile hash,
package manifest hashes, enabled systems, exact command, seed, world geometry, ticks, time scale,
backend, scenario version, expected/actual assertions and artifact checksums. Final qualification
requires a clean committed source tree. A renderer-only screenshot is not a simulation assertion.

Minimum per-task evidence: failing test before code, passing test after code, package tests, schema
round-trip, continuation comparison where authoritative state changes, review disposition and commit.
Store final artifacts under `docs/perf/v0.5/`, never overwrite old qualification evidence with a new run.

## 2. Canonical small settlement

World: 128×128×32 grid with surface level 16, sea level 8 and seed 42. Fixture construction validates
terrain and installs its authored test clearing; it does not assume a random location is walkable.
Build a two-storey home, nearby kitchen/dining room, separated workshop, infirmary/classroom and
meeting room. Use enclosed rectangles with explicit doors, access cells, stairs and roof coverage.

Population: 12 named residents, 10 adults and 2 children; 3 households, 2 friend pairs, one mutually
eligible adult romance pair, one asymmetric admiration edge, one mentor/student pair. Three starter
traditions each have members plus two unaffiliated residents. The two children have guardians and no
hazardous work priorities. All named data is fixture-owned; no assumed gender/race pairing.

Inventory: 200 timber, 200 stone, 100 raw grain, 100 raw beans, 100 ore, 100 fuel, 40 fiber,
20 treatment supplies and 20 repair parts. Inventory accounting starts after fixture seeding; seeding
is recorded separately and never confused with in-game creation. Give stations explicit empty output
capacity. Tests shrink capacity and remove supply to trigger real failures.

Simple fixture recipes (units are item counts; these are balance defaults for tests):

| Recipe | Inputs | Outputs | Work units | Station |
|---|---|---|---|---|
| Legacy stone tool | 2 stone +1 timber | 1 stone tool | 60 | hand/workbench |
| Planks | 2 timber | 2 planks | 60 | sawbench |
| Cooked meal | 1 grain +1 beans | 1 meal | 120 | kitchen |
| Preserved food | 2 grain | 1 preserved ration | 180 | kitchen |
| Ingot | 2 ore +1 recipe fuel | 1 ingot +1 slag | 240 | furnace |
| Metal tool | 1 ingot +1 plank | 1 metal tool | 180 | workbench |
| Cloth | 2 fiber | 1 cloth | 120 | loom |
| Clothing | 2 cloth | 1 garment | 240 | tailoring bench |

Operating energy/fuel is additional to recipe inputs and recorded separately. Station work advances
one unit per tick at baseline full skill/power for fixtures, with declared modifiers applied in gameplay.
Raw food life: 3 days at baseline temperature; cooked meal: 2 days; preserved food: 30 days.
Cooling at <=5°C halves freshness loss using persisted fractional remainder; no freezing system.
Freshness starts at 1000; spoilage at 0; conversion to waste occurs once. Definitions expose lifetime.
Default container capacity: 100 volume units, each fixture item 1 unit unless definition says otherwise.
Default hand carry: 10 mass units; cart 100; cargo vehicle 1000; freight wagon 2000.
Passenger vehicle 8 seats; passenger carriage 24; driver counts separately against its designated seat.
Default stop dwell 600 ticks, maximum wait 3000 ticks (one in-game hour in the 72,000-tick day).
Transport timing is map-scale: walk 1 tile/60 ticks, road walk 1/40, cart 1/60, road vehicle 1/15,
train 1/6. Costs and energy rates are data-defined; fixture vehicle uses 1 fuel per 60 moving ticks.
Vehicle must have enough fuel for its next committed segment; reserve/spend at entry, no mid-segment
fuel failure that violates safe-stop rules. Powered road movement also uses safe segment boundaries.

## 3. Required end-to-end scenarios

### S01 — Orders have consequences, not personality vetoes

Start one adult with a scheduled Hearth practice and a valid explicit workshop order at that time.
- [ ] Work completes despite value conflict; correct inputs consumed, output created once.
- [ ] One missed-practice/ordered-conflict episode is remembered, with cause and actual witness policy.
- [ ] Explicit Hold survives need/social evaluation until canceled or actual incapacity.
- [ ] After command ends, free-time choice reflects needs, friends and commitments.
- [ ] Switching Avatar↔Colony during work preserves actor ID, escrow and reservation ownership.
- [ ] An impossible/foreign-colony command fails with the precise reason and no mutation.
Tasks: T03,T08,T10,T12,T17. Requirement: LS-01,LS-03.

### S02 — Homes are usable spaces

Construct floors/walls/stairs and persistent furniture through actual blueprint jobs.
- [ ] Residents walk upstairs to assigned beds; no sleeping teleport.
- [ ] Single bed capacity one, double two; third assignment rejected.
- [ ] Removing roof changes shelter and habitability; opening door preserves room ID.
- [ ] Wall split/merge follows documented stable-ID/assignment policy.
- [ ] Locked access and public dormitory fallback both work.
- [ ] Cot/workbench/lantern remain queryable entities after blueprint deletion and save/load.
Tasks: T04–T06,T16,T18. Requirement: LS-04,LS-09.

### S03 — Real goods support a household

Use only initial fixture stocks and actual crop harvests.
- [ ] Cook, eat, sleep, haul and craft complete as physical activities.
- [ ] Missing one input stops a recipe/build and shows exact deficit.
- [ ] Output-full stalls; stock target stops at requested total including in-flight output.
- [ ] Hauling, cancellation, death and destination destruction conserve custody and quantities.
- [ ] Repeated harvest without regrowth yields nothing; spoiled food becomes waste once.
- [ ] Explicit recipe conversion and declared losses account for every inventory delta.
Tasks: T02,T07–T09,T19. Requirement: LS-05.

### S04 — Relationships and communities emerge from activities

Run distinct shared meals, work and care activities with cooldowns; reorder entity storage between runs.
- [ ] Three positively appraised shared-meal episodes cross authored friendship thresholds.
- [ ] Two directed appraisals may differ; reordering records does not change outcome.
- [ ] Proximity alone cannot farm infinite affinity; cooldown works across saves.
- [ ] Eligible adult mutual partnership can form and end; minor/one-sided proposals fail.
- [ ] Shared doctrine produces distinct personal choices; secular/unaffiliated state is valid.
- [ ] Membership changes and institution splits require explicit approval; loyalty never steals control.
- [ ] Private facts are not learned colony-wide without witness/notice rules.
Tasks: T10–T12,T17. Requirement: LS-02,LS-03.

### S05 — Care and population continuity

Remove food or expose an unprotected pawn to an authored unsafe temperature, then restore care.
- [ ] No health damage before grace + first damage interval (7,800 ticks).
- [ ] First health loss is exactly one; combined distinct causes are explicitly summed, not merged away.
- [ ] Treatment consumes one supply per commenced treatment course; no repeated consumption per tick.
- [ ] A treatment course lasts 3,600 ticks; recovery ticks every 600 while adequately fed/rested.
- [ ] Incapacity at <=10 prevents impossible work; death clears claims and preserves identity history.
- [ ] Adoption/recruitment requires acceptance, guardian and capacity checks.
- [ ] Accelerated test calendar crosses birthday/adult boundary; production calendar stays unchanged.
- [ ] Death of controlled hero returns to Colony Mode; selecting a permitted successor is explicit.
Tasks: T13,T14,T17. Requirement: LS-06.

### S06 — Learning unlocks real improvements

Start with domestic craft only; provide classroom/station, mentor, student and research goods.
- [ ] Actual instruction improves skill; absent mentor or blocked classroom prevents progress.
- [ ] Research progress consumes work/materials, survives cancellation/save, and unlocks exactly once.
- [ ] T17 UI submits project selection, explains prerequisites and shows actual progress plus one unlock notice.
- [ ] Locked buildings/recipes cannot be constructed through direct command bypass.
- [ ] Unlocks apply to one colony; definition cycles/missing prerequisites fail admission.
Tasks: T15,T17,T20. Requirement: LS-06.

### S07 — Factory economy under scarcity

Run generator/battery/furnace/assembler connected by belts/inserters; bedroom nearby.
- [ ] Input/output/energy balances reconcile every step; battery never negative or over capacity.
- [ ] Brownout and missing fuel pause work; repair requires actual parts and labor.
- [ ] Full output prevents finishing commit; opposing inserters cannot duplicate a lot.
- [ ] Cancel refunds only eligible escrow, not operating energy/fuel/tool wear.
- [ ] Active machinery raises local noise/heat and affects nearby comfort.
- [ ] Removal returns goods safely or rejects; it never silently deletes buffered items.
Tasks: T20,T21,T26. Requirement: LS-07.

### S08 — Freight and commuting

Create distant extraction store, town workshop, passenger origin/destination stops and track siding.
- [ ] Freight is loaded, moves with vehicle and unloads once into permitted capacity.
- [ ] Worker walks to stop, reserves seat, boards, rides, disembarks and reaches work.
- [ ] No simultaneous walking/on-board location; missed departure waits or replans.
- [ ] Fuel shortage strands safely and towing preserves goods/passengers.
- [ ] Opposing trains never share occupied block; tail occupancy remains until clear.
- [ ] Occupied/committed infrastructure removal is rejected; future route edit stops at safe boundary.
- [ ] No-refuge dispatch/cyclic wait produces actionable reason, not a coordinate jump.
- [ ] Finite maximum stop wait prevents indefinite load waiting, with route status visible.
Tasks: T22–T26. Requirement: LS-08,LS-09.

### S09 — Modding, saves and replay

For each stage checkpoint at least one pending operation, then compare uninterrupted/resumed runs.
- [ ] Freeze authoritative hash at checkpoint, then compare hashes at +1,+60,+600,+7200 ticks.
- [ ] Hash records, queues, leases, IDs, schemas and scheduler state; exclude UI/cache-only data.
- [ ] Native and WASM base rules match for fixtures; replacement suppresses original execution.
- [ ] Sample mod extends trait/belief/room/recipe/vehicle without engine enum changes.
- [ ] Missing authoritative definitions refuse load clearly, preserving source save.
- [ ] v0.4 affinity migrates without fabricated romance; floor-only furniture is not guessed.
- [ ] Unknown new save versions and malformed overlarge data fail before allocating unbounded memory.
Tasks: T01,T27,T28. Requirement: LS-10.

### S10 — Full settlement at scale

World 512×512×64 with 1,000 pawns, 10,000 animals, 50,000 plants; valid authored terrain and ecology.
Split pawns among 250 households, 100 institutions, 500 rooms across at least four levels.
100 workshops, 50 powered machines, 20 road vehicles, 10 trains, 10,000 goods lots and 20,000
ordinary directed social edges; add durable family/partnership links outside ordinary cache tests.
Have at least 800 able pawns engaged in work/travel/needs/social activity throughout the sample,
with replenished valid jobs and genuine resource constraints. 200 general world events are v0.6,
not a claimed v0.5 feature; their future budget must use this colony baseline.

- [ ] Warm 7,200 ticks, measure 72,000 ticks/sample, 5 samples for seed 42; report all samples/median.
- [ ] Median throughput >=180 ticks/s; p95 tick <=16.67ms. Report p99 and maximum, never hide spikes.
- [ ] Every eligible pawn receives decision evaluation within 120 ticks; all age/region cohorts have
  nonzero social updates over a day. A subsystem-disabled run is invalid regardless of speed.
- [ ] No eligible event waits >600 ticks at rated load; overload reports backpressure without drops.
- [ ] Room rebuild sample of 16,384 affected interior cells settles within 120 ticks.
- [ ] Warm save load <=5s; cold <=10s. Document cache procedure and five samples for each.
- [ ] Inspector request of 128 rows completes within 100ms p95 locally; 64-KiB page bound holds.
- [ ] A separate 1,000,000-tick soak has zero leaked reservations, duplicate effects or unexplained goods.
- [ ] RSS and save size reported at start/middle/end; after warmup, repeated identical activity has
  no >5% unexplained memory growth over final half (exclude expected durable population history,
  quantify it separately). No fixed-memory-size claim without actual host quota measurements.
Tasks: T29,T30. Requirement: all LS, especially LS-10/11.

## 4. Failure matrix beyond happy paths

| Fault | Required result | Owner |
|---|---|---|
| Guest trap after staged goods transfer | Roll back goods, facts and claims together | T02/T27 |
| Worker stops/dies while carrying | One preserved cargo location; released job claims | T07/T13 |
| Output capacity changes between plan/commit | Stale/capacity rejection; no partial conversion | T08/T21 |
| Player sorts roster during direct control | Same EntityId remains controlled | T17 |
| Social event queue reaches cap | Producer transaction rejected with backpressure; no lost effects | T10 |
| Family member evicted from ordinary edge cache | Durable tie and scores retained | T11 |
| Empty/invalid exterior room scan | Bounded frontier; exterior classification, no phantom owned room | T05 |
| Machine removed while powering neighbor | Network invalidated and consumer pauses | T20/T21 |
| Vehicle passenger target destroyed | Stop safely; report/replan without teleport | T23/T25 |
| Duplicate accepted recruitment command | Exactly one pawn and one initial inventory | T14 |
| Save during damage grace timer | Same next damage tick on resume | T13/T28 |
| Mod definition removed or renamed | Explicit migration or safe refusal; no arbitrary fallback | T27/T28 |

## 5. Visual and usability acceptance

Manual journey: embark → build home → assign bed → grow/cook/eat → set workshop stock target → inspect
friendship cause → schedule ritual → issue conflicting order → observe continued work and memory →
recruit/adopt → teach/research → power a machine → set cargo and commuter routes → save/load → continue.
Use both single Founder and charter starts. Capture screenshots/video and actual server tick/hash at
milestones. Confirm all important controls via keyboard and at 100%,150%,200% UI scale; ensure overlays
have text/symbol cues. At 1,000 pawns the UI must filter rather than spawn every row at once.

Live pagination check: pin a >128-row dossier/relationship projection, fetch all pages while ticks,
relationships and roster changes continue, and prove no repeated or missing rows from that pinned
snapshot. Refresh shows the new state. Test snapshot expiry, per-session LRU eviction, QueryTooBroad,
unauthorized cursor reuse and edits using stale row revisions. Never require pause to finish paging.

No known blocking issue in controls, resource conservation, migrations, accessibility of essential
controls or scale may be hidden as polish. A reviewer signs off the scenario evidence; owner playtest
feedback is tracked separately from automated tests and never represented as already received.
