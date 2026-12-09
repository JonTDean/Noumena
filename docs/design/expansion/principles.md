# Shared simulation and product principles

Status: proposed future requirements. Authority: owner decisions recorded in [decisions](decisions.md).
Read [contracts](contracts.md) for concrete boundaries and [baseline](baseline.md) for observed code.

## P-01 — Player authority

A valid explicit order takes priority over personal preference, need scoring, beliefs and institutional
requests. Dangerous is not synonymous with invalid. An authorised pawn can be ordered into danger;
exposure, exhaustion and injury still occur and are explained. Reject only concrete constraints such
as no access, insufficient goods, an unreachable destination or physical incapacity. Do not silently
replace a failed explicit command with an unrelated autonomous action in the same acknowledgement.

Autonomy chooses among feasible candidates using work priority, urgency, capability, travel effort,
personal interest and group interest. Preserve reason contributions so a player can inspect the
choice. Institutional goals may propose work or spend delegated resources; they cannot secretly
revoke player control. Consent is a relationship prerequisite, not permission to ignore unrelated work.

```mermaid
flowchart TD
    Input[Action request] --> Explicit{Explicit player order?}
    Explicit -->|Yes| Feasible{Physically possible and authorised?}
    Feasible -->|Yes| Execute[Reserve resources and execute]
    Feasible -->|No| Explain[Reject with concrete reason]
    Explicit -->|No| Candidates[Build feasible autonomous candidates]
    Candidates --> Rank[Compare work urgency personal and group reasons]
    Rank --> Execute
    Execute --> Facts[Commit consequences and visible feedback]
```

## P-02 — Shared physical reality

One resident retains identity across avatar control, work, care, family, combat and travel. Goods have
one custody location. Machines, hand crafting and autonomous jobs consume the same items. A vehicle
is not merely a stock counter; it has location, occupancy, capacity, costs and a recoverable journey.
World boundaries do not reset illness, obligations, costs or ownership.

Room labels matter only if occupancy, shelter, access, furnishings and activities use them. Religion
matters through practices, choices, resources and relationships; a descriptive string alone is not
acceptance. An industrial recipe needs an obtainable source and a useful sink.

## P-03 — Deterministic time and aging

The base calendar is 60 simulation ticks/second, 72,000 ticks/day, 30 days/season, 120 days/year.
Human adulthood is 18 biological years = 2,160 biological days. Calendar dates derive from elapsed
simulation ticks, not wall-clock time or the number of frames drawn. Pause advances neither calendar
nor biology. Speed changes advance simulation ticks faster; slow hardware cannot age residents
relative to the calendar. Servers advance while their simulation runs; stopped servers do not invent
wall-clock catch-up on restart.

Record age-at-epoch and epoch tick, with chronological and biological age separately. This permits
adult founders at world tick zero. Default biological rate is 1:1; proposed optional rates are 4:1 and
12:1, persisted and displayed as world settings. A setting change affects future increments only.
Pregnancy, crop growth, infections, seasons, cooldowns and production stay on calendar time. Display
both ages when rates differ. All age-sensitive systems use the same species-defined life-stage result.

Legacy records need a schema-aware conversion. Do not multiply every mod's adult-age value by 120.
Known base-game 18-day initialization is reconciled against provenance. Preserve already established
adult/elder status and label inferred ages without inventing relationship history.

## P-04 — Knowledge, identity and society

Social facts reach participants, witnesses and explicit communication recipients. Do not give every
pawn knowledge of an unseen incident. Durable kinship and partnerships outlive ordinary relationship
cache eviction. Death ends active jobs and creates consequences without deleting a person's history.
Genetics can influence biological capacities, not mechanically dictate faith, ethics or faction loyalty.

Use deterministic rules and data definitions. No runtime language-model service is required for
personality, dialogue selection, decisions or event narration. Text communicates already committed
facts rather than inventing outcomes that never occurred.

## P-05 — Fair scarcity and recovery

Reservations prevent two consumers spending the same goods. Cancelled work releases unused inputs;
energy, fuel, wear and completed irreversible transformations stay spent. Failure creates a visible
state and recovery options rather than disappearing. Overflow, blocked output, lost access and
unreachable paths must be observable before queues become invisible deadlocks.

Conservation means quantities balance against explicit transformations, sources and sinks. Mining
converts a deposit into lots; harvest consumes biomass; spoilage converts food; a recipe has named
inputs and outputs. Count-only counters cannot mint resources after focus changes or load.

## P-06 — Living background worlds

Keep exact named residents, domestic animals, lots, buildings, ownership and obligations. Anonymous
wildlife/vegetation may use aggregates within declared bounds. Background production batches must
still satisfy inputs, capacities, elapsed time and costs. Births, deaths, treatment emergencies,
combat, floods and other consequential events promote affected regions to adequate simulation detail.

There is no promise that coarse and fine simulation produce identical incidental movement histories.
There is a promise of deterministic continuation under the same tier schedule, conserved resources,
persistent identity and no focus-switch exploit. Repeated visits cannot reset aging or avoid loss.

## P-07 — Scale without hollow features

Bound scheduling and queries; retain queue cursors and measure oldest pending work. Never achieve
scale by disabling social processing, freezing remote colonies, skipping costs or counting synthetic
defenders as real residents. TPS alone is insufficient. Report useful work completed and queue growth.

## P-08 — Modding, multiplayer and presentation

All new gameplay has public definitions, commands/events, bounded queries and client extension points.
New content packages are ordinary mod packages; base game code does not gain secret shortcuts.
Server authority resolves ownership and arrival order. Client displays use stable IDs and revisioned
views, never roster indices. UI panels explain reasons, resource requirements and consequences.

Localisation uses keys and typed arguments. Colour is supplemental to labels/icons. Features must be
operable in both control modes where meaningful; keyboard bindings and UI scaling remain respected.
