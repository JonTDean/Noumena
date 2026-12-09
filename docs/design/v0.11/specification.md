# v0.11 behavioural specification

Authority: [shared principles](../expansion/principles.md) and [contracts](../expansion/contracts.md).
Requirement IDs `CS-01` through `CS-12` are stable traceability anchors.

## CS-01 — Provenance and baseline

Purpose: distinguish code presence from playable integration.
Pin commit, branch, package versions, dirty paths, schemas, and known limitations before work.
Capture old saves with active workers, carried items, construction, factions, and world transfers.
Every claimed feature identifies its actual command entrypoint, host rule, persisted state,
client projection, and evidence. A missing link is an integration task, not a passing feature.
Never rewrite historical evidence to make an old benchmark certify the new workload.
Acceptance: a reviewer can reproduce every baseline observation from its pinned source or artifact.

## CS-02 — Stable identities

A person has one canonical entity identity regardless of roster order, control mode, world,
faction membership, job, household, clinical status, or combat participation.
Names and local numeric IDs are not sufficient migration keys.
Document namespace and provenance when linking historical records.
Keep dead people as durable referenced identities; release active work and control leases.
Unmatched legacy combat units remain explicit transient combat actors, not newly recruited residents.
Future raids cannot create defenders merely to satisfy a target defender count.
Mods create and inspect people through the same identity contract.
Acceptance: selecting a resident, sorting the roster, changing world, and rejoining preserves selection.

## CS-03 — Single-custody goods

An item lot has definition, quantity, quality, condition/freshness, ownership, custody, and revision.
Ground, carried, container, vehicle, and escrow are mutually exclusive custody locations.
A carrying animation or roster summary is a projection; it is not another stock entry.
Splitting and merging conserve quantities and preserve compatible item attributes.
Different freshness, ownership, or quality cannot be silently merged into an incompatible lot.
Zero-quantity lots cease to be active; durable transaction receipts retain their historical identity.
Checked arithmetic rejects overflow before mutation.
Acceptance: total resource accounting survives repeated pickup/drop, partial transfer, cancellation,
death, and reconnect, with explicit creation and consumption entries explaining every difference.

## CS-04 — Commands and commitments

The server derives actor authority from the authenticated session, not the claimed colony field.
Unknown sessions, foreign targets, invalid quantities, stale revisions, and unsupported operations fail.
Reserve required goods and capacity, validate all affected revisions, then commit atomically.
An acknowledgement is emitted only after commit; retry returns the original outcome.
Persist deduplication watermarks and recent receipts. An expired request cannot become new work.
Commands may not return success from a catch-all handler without executing the requested action.
Danger alone is not an invalid command. Missing access, capability, or physical resources is.
Acceptance: replaying a command after save/rejoin neither duplicates its effect nor changes its result.

## CS-05 — Runtime bridge

Bind the settlement entrypoint to the authoritative host context, entity storage, event stream,
command queue, and transaction output. Never instantiate a fresh empty engine each tick.
Derived indexes may be rebuilt; identities, queues, leases, progress, and clocks must persist.
Execute room updates, social facts, decisions, jobs, care, production, environment, and transit
through the existing phase contract; preserve public phase ordering for admitted legacy mods.
A subsystem that did no work reports why: no demand, blocked input, cadence, or budget queue.
Acceptance: a public server command causes an observed persisted change without direct test mutation.

## CS-06 — Material-dependent work

Mining resolves terrain material before modifying the tile and emits the corresponding yield.
Harvesting resolves a live harvestable source, checks maturity, consumes or changes that source,
and produces its authored output; it cannot produce timber from an arbitrary empty coordinate.
Construction reserves and delivers its complete material requirement before completion.
Crafting resolves a recipe, station/tool capabilities, inputs, work, and output capacity.
Direct avatar crafting uses the same transaction service as a colony worker.
A blocked output preserves completed work and reserved outputs without spawning goods into limbo.
Acceptance: iron ore produces iron-bearing goods, stone produces stone, and no-input crafting fails.

## CS-07 — Work, interruption, and explicit orders

Keep explicit orders identifiable while navigation and job steps change internally.
A valid Hold persists through needs and belief evaluation until cancelled or made impossible.
Autonomous decisions select feasible candidates using current priorities and personal/group scores.
If an explicit action becomes impossible, expose its reason and release unusable leases;
do not report a successful replacement action under the old request.
Cancellation refunds unused escrow; spent energy, fuel, and wear remain spent.
Death or incapacitation releases claims and produces recoverable physical possessions.
Acceptance: interrupt a job at every reservation/commit boundary and account for all materials.

## CS-08 — Social, care, and research adapters

Actual activities emit uniquely identified facts with participants and witness scopes.
Social evaluation must select an action or explained idle state, not only increment counters.
Care reserves a real caregiver, patient, accessible bed when required, and treatment supplies.
Research consumes actual work and materials and changes the colony's persisted unlock set.
Existing shallow models remain the scope here; v0.13 supplies deeper social and clinical content.
Acceptance: a witnessed rescue affects a relationship; treatment changes a real resident's health;
research unlocks a recipe that the same colony can then execute.

## CS-09 — Combat and trade adapters

Combat references actual positions, capabilities, equipment, health, and ownership.
Damage changes the same resident record used by work and care.
Defeated actors release jobs and leave accountable possessions; no duplicate combat-only inventory.
Trade reservations prevent offered goods from being simultaneously eaten, crafted, or sold elsewhere.
Settlement of trade transfers actual lots and consideration atomically.
Legacy synthetic defenders may resolve their recorded encounter but cannot become free recruits.
Acceptance: an injured defender is the resident subsequently treated in the colony infirmary.

## CS-10 — Gate and background reconciliation

A travel manifest names stable people, equipment, lots, and destination references, not only counts.
Validate gate access and destination capacity before departure commitment.
Transit has one authoritative custody owner. Source and destination projections cannot both count it.
Transfer relationships by reference; do not clone distant family members into the destination world.
Background worlds preserve named actors and obligations; aggregate totals are summaries.
Promote affected regions for consequential events instead of deciding a person's death from a stock counter.
Acceptance: focus switching and repeated travel retries cannot improve stocks or evade an injury.

## CS-11 — Clock and age

One calendar day is 72,000 simulation ticks; one season is 30 days; one year is 120 days.
Human adulthood defaults to 18 years, hence 2,160 calendar days at biological rate 1.
Store age at an epoch so adults can exist on world day zero without unsigned date underflow.
Pause advances neither date nor age; game speed changes tick execution, not calendar ratios.
Default biological rate is 1; explicitly selected faster-generation settings affect future accrual.
Pregnancy, crops, disease, work, and cooldowns retain calendar timing rather than inheriting that multiplier.
Clock configuration is saved and server authoritative. Background worlds use the same elapsed ticks.
Acceptance: birthday and life-stage boundaries agree across pause, speed, migration, and resume.

## CS-12 — Explainable projections

Client rows key by stable identity and revision, not list position.
Show authoritative work phase, inventory custody, reserved quantity, and blocked reason.
Distinguish pending input, accepted action, committed effect, and rejected action.
Queries are bounded and stable under concurrent updates; pagination cannot silently omit or duplicate rows.
Only disclose information the viewing session may inspect.
Acceptance: two colonies see their permitted state and cannot infer private inventories through UI queries.
