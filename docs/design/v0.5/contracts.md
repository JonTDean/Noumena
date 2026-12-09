# v0.5 shared contracts and implementation boundaries

> **2026-12-08 integration:** Read the [active-worktree transition note](integration-2026-12-08.md) before implementation.
> It supersedes the older v0.4-only baseline/API and absent-networking assumptions below.

Parent: [specification](../2026-12-07-v0.5-living-settlements.md).
These are proposed v0.5 contracts, not claims that these types exist in v0.4.
T01 freezes their Rust/WIT equivalents against the final v0.4 API. Names below are stable across the
workplan; changing a name requires updating every consumer before parallel work resumes.

## 1. Module ownership and structure

New domain exports:
- SDK: `crates/noumena_mod_sdk/src/schema/settlement/mod.rs` with children `people`, `places`, `economy`.
- Rules: `content/base/rules/src/settlement/mod.rs` with children `people`, `places`, `economy`.
- Server projections/commands: `crates/noumena_server/src/protocol/settlement/mod.rs`.
- Client: `crates/noumena_client/src/settlement/mod.rs` with children `people`, `places`, `economy`.
- Integration tests: `crates/noumena_server/tests/settlement.rs` entrypoint, with support and grouped
  tests in `crates/noumena_server/tests/settlement/{people,places,economy}/`.
- Content: `content/base/data/settlement/{people,places,economy}.toml` plus declared assets.
- Docs: this packet and eventual `docs/modding-settlements.md`.

Each domain has up to three cohesive subdomains. Rules people: identity, social, community;
places: buildings, rooms, environment; economy: goods, production, transport.
Use meaningful `mod.rs` exports and up to three supporting source files per directory. The integration
owner owns root module declarations, manifests, scheduling registrations and shared codecs. UI owners
own only their client domain and request shared HUD edits through the integration owner.

The inspected SDK `schema/` has a `pawns/` child and rules `src/` has multiple existing children.
T01 must count the FINAL tree. If insertion exceeds three governed children, group related ecology
and pawn rules under a simulation domain in an isolated mechanical commit with compatibility exports,
before adding settlement. No ad-hoc exceptions or duplicated old/new modules.

## 2. IDs, values and envelopes

Reuse SDK `EntityId`, `Coord`, `ComponentId` and `HostResult` rather than redeclaring them.
Newtypes: `ColonyId(u64)`, `SessionId(u64)`, `RequestId(u64)`, `Revision(u64)`,
`EventId(u64)`, `ReservationId(u64)`, `RoomId(u64)`, `RouteId(u64)`; zero is invalid for allocated IDs.
`DefinitionRef` is a qualified `namespace:name` string in serialized content/save manifests;
registry handles are resolved locally per admitted package set. All allocations are monotonic,
checked and saved. Reuse is forbidden while any authoritative reference can survive.

- `Tick = u64`; `Quantity = u32`; mass/volume/energy totals use checked `u64`.
- `Score = i16` constrained to -1000..1000; commitment/temperament/quality 0..1000.
- `ReasonCode` is a definition reference with bounded typed arguments, not arbitrary UI prose.
- UTF-8 display names <=128 bytes; descriptions <=1024 bytes; definition names <=128 bytes.
- Coordinates validate against world bounds before expansion or allocation.
- Every decode validates counts BEFORE allocating; reject trailing bytes, unknown required tags,
  invalid enum values, out-of-range scores, duplicate IDs and arithmetic overflow.

`CommandEnvelope { session: SessionId, request: RequestId, colony: ColonyId,
expected_revision: Option<Revision>, command: SettlementCommand }`.
The server validates session control and target ownership before dispatch. Arrival tick and execution
sequence are server-assigned. Repeated `(session,request)` returns its recorded outcome without
reapplying. Persist the latest 256 acknowledged results per session plus a high-water request ID;
older requests return ExpiredRequest rather than execute again. IDs increase per session; an unseen
ID below the high-water mark is rejected. Batch order is server sequence, then session ID for a tie.

`CommandResult { request, applied_tick, revision, outcome: Applied | Rejected(ReasonCode) }`.
Entity mutation commands require expected revision. Move/tool streams are ordered inputs and do not
require a revision per simulation step. Acknowledgments never claim success before host commit.

## 3. Authoritative records

Records are separate opaque public components with independent schema versions, not one enormous
pawn blob. Existing PW01 remains readable through migration; v0.5 writes the new component set.
No base/client consumer decodes a component by slicing magic offsets outside its shared codec.

| Record | Required fields / invariants |
|---|---|
| Identity | entity, colony, name, birth_day, adult_age_days, life_stage, appearance_ref, calling, traits, temperament, interests |
| Skills | entity, sorted definition→level/xp entries; preserve five existing skill meanings |
| Agency | explicit order ID/state, work priorities, schedule, active goals, last decision reasons |
| SocialEdge | from, to, six scores, last interaction tick; unique directed pair |
| Kinship | entity IDs, link kind, start/end ticks; survives death; never held only in edge cache |
| Partnership | pair, status, start/end ticks, mutual consent event IDs; adult validation |
| Memory | owner, event ID, appraisal, importance, expires/decay, participant refs |
| Membership | pawn, group, role, commitment, joined tick, current proposal |
| BeliefState | pawn, primary definition optional, personal value weights, practice timestamps |
| Household | colony, members, guardians, rooms, shared goods permissions; no ownership transfer by mere friendship |
| Institution | colony, kind, members/roles, goals, schedule, room/container refs |
| Building | definition, colony, anchor, orientation, footprint, access points, condition, revision |
| Room | ID, level, region revision, tile spans, shelter, assigned uses, assignments, environment |
| Container | owner/location, filters, capacity, target levels, reserved capacity, revision |
| ItemLot | definition, quantity, quality, freshness, single location, revision |
| RecipeOrder | station, recipe, mode, target count, priority, state, escrow, work_done |
| Health | conditions, treatment plans, mobility and work modifiers, caregiver/bed reservations |
| Research | colony, unlock set, selected project, work/material progress |
| PowerNode | network, producer/consumer/storage kind, capacities, priority, condition |
| Vehicle | definition, colony, footprint, position, seats, cargo container, driver, energy, route state |
| Route | colony, ordered stops, service type, schedule, wait policy, revision |
| TransitReservation | route/vehicle, block/seat/cargo capacity, holder, state, lease |

Ordinary social edges: max 64 directed active edges/pawn. Admission ranks by importance then last
interaction then peer ID; evict least important old ordinary edge. A full cache does not delete a
family/partnership link. Relationship scores for such durable links live in the durable record once
outside the active cache. Memory: 128 recent entries/pawn, 32 pinned milestones; merge low-importance
repeats before eviction. Archive only descriptive history, never active obligations or current effects.

A record page is <=64 KiB. Large collections use stable-ID ordered pages, not a single giant component.
Total persistent quotas must fit actual host limits measured at T01/T29; raising limits requires
accounted memory measurements, not disabling sandbox bounds. Session command payload <=16 KiB;
bulk designation at most 4096 cells per command and explicitly split by UI for larger selections.

## 4. People interfaces

SDK domain contains the records above, `ActionCandidate`, `Decision`, `FactEvent` and reason types.
Rules adapters return edits for the host transaction; they do not mutate rendering/world internals.

```rust
fn choose_action(ctx: &DecisionContext, candidates: &[ActionCandidate]) -> Decision;
fn apply_fact(state: &mut SocialState, event: &FactEvent) -> Result<SocialEffects, RuleError>;
fn appraise_order(ctx: &BeliefContext, order: &OrderIntent) -> Vec<MemoryIntent>;
fn propose_membership(ctx: &CommunityContext, pawn: EntityId) -> Option<MembershipProposal>;
```

`DecisionContext`: tick, pawn, explicit order optional, needs, enabled work priorities, memberships,
goals, and accessible candidate view. `ActionCandidate`: stable action ID, work category optional,
priority, feasible flag/reason, normalized scores for urgency/travel/skill/personal/group and target.
`Decision`: selected action or idle, rank breakdown and rejected dominant reason.

If explicit order is feasible, return it before any score comparison. If infeasible, return its typed
failure, release leases and await a new order; do not fabricate an autonomous replacement in the same
command result. Autonomous work first compares category priority (1 highest, 0 disabled); within an
equal category use `4*urgency + 2*skill + personal + group - 2*travel`, all terms -1000..1000 with
travel 0..1000. Stable action ID then target ID breaks ties. Free-time candidates use the same score
without work category. Need urgency >=900 schedules self-care before autonomous work, not explicit work.

`SocialState` is a transaction-scoped accessor for directed edges, durable ties, memories and event
watermarks. `FactEvent`: ID, tick, source, kind definition, participants (<=16), target optional,
location optional, typed payload (<=4096 bytes). Events apply exactly once per consumer.
Public social facts never assert unobserved knowledge: participants and witnesses within authored
perception radius receive facts; institution notices reach members explicitly. No omniscient global
punishment for an unwitnessed act. Witness candidate queries are bounded spatial queries.

Continuous routines at a fixed interval are staggered by entity ID. Default decision interval 60 ticks,
max 64 pawn decisions/tick; direct commands are processed every tick. Event reactions are queued and
budgeted at 256 facts/tick. Facts are never silently dropped: reject producer transaction with a clear
quota reason if bounded queue capacity (65,536) would be exceeded. Save queue cursors/order.

Defaults: conversation pair cooldown 3,600 ticks, practice period one day, routine memories expire
in 3 days, major memories in 30 days. Permanent family/partnership milestones are not timed memories.
New friendship requires affection >=300 and trust >=200 after >=3 distinct qualifying interactions;
romance additionally requires both attraction >=400, eligible adults and mutually accepted proposal.
Value-conflicting explicit work produces one memory per order/practice episode, not per tick.

## 5. Places interfaces

```rust
fn invalidate_rooms(delta: &TerrainDelta, index: &mut RoomIndex);
fn rebuild_rooms(index: &mut RoomIndex, world: &dyn SpatialRead, budget: u32) -> RoomDelta;
fn assess_room(room: &RoomRecord, buildings: &[BuildingRecord], policy: &RoomPolicy) -> Suitability;
fn reserve_use(request: &UseRequest, ledger: &mut ReservationLedger) -> Result<UseLease, RuleError>;
```

`TerrainDelta` includes changed coordinates and old/new geometry revisions. `RoomIndex` is a dirty
region queue plus completed regions; `SpatialRead` is an SDK host-backed read-only adapter.
`RoomDelta` contains stable room changes, assignment warnings and invalidated revisions.
`Suitability` lists requirement checks and 0..1000 comfort, not just a boolean room name.
`UseRequest` contains actor, object, slot, tick and expected revision. `UseLease` has ID and expiry.

Room identity: new room ID allocated once per discovered component. On split, component containing
lowest existing furniture ID keeps old room ID (or lowest coordinate if none); other components get
new IDs. On merge lowest previous room ID survives; assignments follow furniture, and conflicting
room uses become a visible NeedsReview state. No truncation of huge connected exteriors: mark exterior
and process bounded frontiers until settled. Room query while unsettled returns Rebuilding.

Default room rebuild budget 4096 visited cells/tick. Region connectivity uses four horizontal
neighbors; stairs are explicit vertical portals. Doors form stable boundaries independent of opening.
Roof checks use overhead occlusion index, updated by edits; no full-height raycast per pawn per tick.
Environment recomputes dirty rooms every 60 ticks; no environmental update when paused.

Temperature stored in tenths Celsius. Baseline 200, comfortable 160..260; authored species ranges
may differ. In each environment step apply bounded approach toward exterior plus integer heat from
sources; insulation scales approach, open doors mix adjacent room values using an order-independent
snapshot. Each cell's daylight contribution is 1000 if open to sky else 0; fixtures contribute an
authored bounded radius to room light. Noise sums active source contributions with distance falloff,
clamped 0..1000. Benchmarks must include running machinery beside inhabited rooms.

## 6. Goods and transaction interfaces

```rust
fn reserve_transfer(req: &TransferRequest, view: &GoodsView) -> Result<TransferPlan, RuleError>;
fn commit_transfer(plan: TransferPlan, tx: &mut SettlementTransaction) -> Result<Receipt, RuleError>;
fn plan_recipe(req: &RecipeRequest, view: &EconomyView) -> Result<RecipePlan, BlockedReason>;
fn step_recipe(plan: &mut RecipeState, inputs: &ProductionInputs) -> Result<ProductionEdits, RuleError>;
```

`GoodsView`/`EconomyView` are immutable views with revisions. `TransferRequest`: actor/colony, source
lot, destination, quantity, purpose, expected revisions. `TransferPlan`: source and destination
revisions, exact quantity, source reservation and reserved destination capacity. `Receipt`: transfer
ID, old/new lot locations/quantities, applied tick. `RecipeRequest`: order/station/recipe/count.
`RecipePlan`: exact input lots, escrow container, outputs, tools, work and energy. `ProductionInputs`:
tick delta, worker skill, station condition, allocated energy. `ProductionEdits`: escrow consumption,
outputs, tool wear, state transition and facts, committed together.

`SettlementTransaction` stages all record edits, spawns/despawns and facts with read revisions,
validates capacity and conservation, then uses the existing host's atomic command mechanism. If final
v0.4 does not support cross-record atomicity, T02 adds a bounded transaction service before consumers.
Host service supports generic records/reservations; recipe/social policy stays in the package.
`RuleError`/`BlockedReason`: MissingInput, NoCapacity, NoAccess, NoRoute, StaleRevision, Occupied,
NoPower, NoFuel, Incapacitated, InvalidDefinition, QuotaExceeded, Overflow, ExpiredRequest.

A committed transfer consumes its reservation token. Reusing the same TransferPlan cannot apply again:
it returns StaleRevision/ExpiredReservation without mutation. This transaction-level protection is
independent of T03's command request cache. Add ExpiredReservation to the RuleError variants.

Lease defaults: 600 ticks, renewal every 120 ticks ONLY with actual progress or a still-valid bounded
route wait. An unreachable job cannot renew indefinitely. Expiry clears both source and destination
claims; carried goods remain with carrier. Partial loads create explicit lot splits. Rejoining/saving
never restores goods from a speculative client copy.

Recipe state machine: Queued → Reserving → Fetching → Ready → Working → OutputBlocked/Completed.
Canceled/Failed are terminal; exactly one finalization path releases/refunds according to parent spec.
Blueprints reuse the same material escrow and work checks; completion requires both, including Avatar
Mode and tactical build. Completed recipe outputs must obey their declared mass/quantity transform;
transfers strictly conserve quantity. Waste/byproducts and recipe conversion are explicit ledger facts.

## 7. Transport and power interfaces

```rust
fn allocate_power(nodes: &[PowerNode], supply: u64) -> Result<PowerAllocation, RuleError>;
fn plan_journey(req: &JourneyRequest, graph: &TransportGraph) -> Result<Journey, BlockedReason>;
fn reserve_blocks(req: &BlockRequest, ledger: &mut RailLedger) -> Result<BlockLease, BlockedReason>;
fn step_vehicle(state: &VehicleState, input: &VehicleInput) -> Result<VehicleEdits, RuleError>;
```

`PowerAllocation`: sorted consumer allocations, battery changes and curtailed energy; conservation
checked every step. `JourneyRequest`: actor/cargo, origin, destination, departure tick, permissions,
mode restrictions and capacity. `TransportGraph`: walk/road/rail nodes and portals with revision.
`Journey`: ordered walking/boarding/riding/unloading legs, ETA and required reservations.
`BlockRequest`: train ID, ordered path, length, request tick, next stop/refuge. `BlockLease` covers
occupied and ahead blocks and releases only when tail clears. `VehicleInput` includes elapsed ticks,
route revision, driver, fuel, reservations and safe destination access. `VehicleEdits` updates all
passengers' location references, cargo and energy in one transaction.

Vehicle states: Parked, Boarding, Loading, Traveling, WaitingSignal, Unloading, Stranded, Maintenance.
Route mutation validates stops and marks affected journeys for replanning. Blocked paths return typed
reasons; no coordinate jump to recovery. A route cycle is legal; a reservation wait cycle is detected
and reported, with dispatch prohibited when no clear refuge exists. Walking fallback is permitted
before boarding; on-board travelers need legal disembarkation first.

## 8. Commands and queries

`SettlementCommand` variants (each carries stable target IDs and typed parameters):
AssignRoomUse, AssignBed, SetHousehold, SetAccess, SetWorkPolicy, SetSchedule,
AcceptPartnership, EndPartnership, AcceptMembership, SetInstitutionRole, AuthorizeProject,
AcceptRecruit, AcceptAdoption, AssignGuardian, SelectSuccessor, SetTreatment, AssignMentor,
SetStoragePolicy, QueueRecipe, CancelRecipe, SetStockTarget, SelectResearch,
PlaceBuilding, DeconstructBuilding, SetPowerPriority, ScheduleRepair,
CreateRoute, EditRoute, AssignVehicle, BoardVehicle, DisembarkVehicle, TowVehicle.
Existing avatar movement and tactical orders remain on PawnCommand with shared validation/accounting.
No client supplies final mood, inventory totals, health outcomes or completed research.

`QueryRequest { colony, subject, sections, cursor, known_revision }`.
`QueryPage { revision, tick, rows, next_cursor, completeness }`.
Sections: dossier, relations, memories, rooms, households, institutions, production, storage, utilities,
research, health and transit. Row types are typed SDK projections, not unrestricted component blobs.
Page limit 128 rows, <=64 KiB. The first page pins a read-only projection snapshot; its opaque cursor
contains snapshot ID, offset and filter identity bound to the authorized session. Later authoritative
changes do not invalidate its pages. Each session may retain two snapshots, each at most 4096 rows
and 4 MiB, expiring after 3600 simulation ticks or explicit close. Least-recently-used snapshots are
reclaimed when the session quota is reached; an expired cursor returns SnapshotExpired, never restarts
silently. If the full filtered result exceeds either bound, return QueryTooBroad and require narrower
filters; never silently truncate. Clients label snapshot tick and offer Refresh. These caches are
presentation state, excluded from saves/hashes; edits still validate current entity revisions.
Snapshot creation is a consistent post-commit read with no mid-copy simulation mutation.
Unknown IDs return NotFound; foreign colony data requires explicit visibility/permission.

Selection and active avatar use EntityId. Removing a selected pawn clears selection with a notice;
removing an avatar returns to Colony Mode and prompts for a successor. Sorting a roster never changes
who is controlled. UI can cache pages, but stale values cannot be submitted as trusted state.

## 9. Schedule and compatibility

Within the existing phase scheduler, declare dependencies rather than relying on registration order:
commands → terrain/building commits → room invalidation → needs/health → social facts → decisions →
reservations → work/production → logistics/transport → environment/maintenance → fact publication.
New facts from the work step are consumed next tick; this prevents unbounded same-tick reaction loops.
Existing ecology/liquid phases retain their accepted ordering; their terrain deltas invalidate room
and route indexes for the next permitted query. Host validation checks actual current geometry.

Mod API target is one minor increment over the QUALIFIED v0.4 API (expected 0.2 → 0.3, verify T00).
Save format likewise increments the qualified version; do not guess the integer from this old checkout.
Store a manifest of exact old/new versions and codec fixtures in T01. No network protocol bump until
the real transport milestone unless a preexisting local envelope independently needs a schema change.

Definition removals required by a save produce a clear MissingDefinition error. Do not silently map
unknown items/beliefs/vehicles to base content. Optional deprecated display-only fields may default.
Disabled mods with authoritative state require their documented migration or refuse load unchanged.
Old schemas remain fixture-tested; transforms are pure, bounded and executed before authoritative play.

## 10. Review-resolved state details

Recipe escrow refunds exclude committed operating fuel/energy/tool wear. Distinguish recipe inputs
from operating-cost receipts in the ledger. Rail commits discrete segments; occupancy protection
includes the committed next segment. Interpolation is display-only. Environment exposure and hunger
use persisted grace/damage timers with rates in spec §17; no missed damage or double damage on load.
Legacy floor-only furniture is never reconstructed heuristically.


## 11. Initial social content effects

Base authored effects per distinct completed interaction (before personal appraisal modifiers):
shared meal +100 affection/+75 trust; conversation +40 affection/+25 trust; shared work +40
respect/+20 trust; care received +100 trust/+75 affection/+50 obligation. Interactions with a negative
personal appraisal invert the affection contribution but do not manufacture attraction. Attraction is
initialized from adult personal preferences and changes only via authored romantic interactions.
The relationship acceptance fixture uses three positively appraised shared meals on distinct episodes
and starts both adult romance candidates at attraction 450. All other edge dimensions start at zero.
These content defaults are not hard-coded into apply_fact; a mod can replace them.


## 12. Navigation dependency before transport

T05 adapts existing public host navigation to building access cells, door permissions and stairs.
Rooms, beds, care and hauling use this before stage B can pass. T22 adds road/cart costs and a
multimodal graph over that existing capability; it does not defer ordinary reliable walking until
transport work. Reject unreachable access cells, replan on geometry/access revision, and never use
straight-line greedy movement as proof that an enclosed-room route is reachable.
