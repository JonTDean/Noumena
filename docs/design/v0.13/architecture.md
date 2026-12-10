# v0.13 architecture and data flow

This is a proposed implementation shape, not a description of completed integration.
Read [baseline](../expansion/baseline.md) before assigning future code work.

## Existing surfaces and reconciliation

The inspected SDK already has directed social edges, durable kinship and partnership records,
belief state, household records, institutions, and witness-scoped facts in
`crates/noumena_mod_sdk/src/schema/settlement/people/social.rs`.
The rules people root owns maps for identities, skills, memories, relationships, health, and research
in `content/base/rules/src/rules/settlement/people/mod.rs`.
These are useful migration inputs, not proof that real residents execute all social actions.

`people/care/population.rs` currently advances a day counter and changes children to adults by
comparing elapsed days to `adult_age_days`. The resident initializer sets that field to 18.
v0.11 owns the correction and canonical clock; v0.13 consumes the corrected contract.

## Ownership boundaries

| Layer | Owns | Must not own |
|---|---|---|
| Core clock | Global simulation tick and calendar conversion | Independent per-UI wall-clock aging |
| Canonical pawn components | Identity, location, ownership and capabilities | Duplicate social-only residents |
| People rules | Appraisal, goals, relationships, lifecycle, institutions | Renderer handles or direct network sockets |
| Economy service | Lots, reservations, receipts, cost commits | Separate clinical or magical item counters |
| Places service | Rooms, stations, access, environmental context | Household membership inferred from floor tiles |
| Realm service | Travel and background scheduling | Replacing named residents with population counters |
| Server | Session authority, command sequencing, bounded projections | Unauthenticated client-selected colony identity |
| Client | Selection, presentation, previews, command requests | Authoritative relationships or treatment outcomes |

```mermaid
flowchart LR
    World[Committed world action] --> Facts[Fact and observation records]
    Facts --> Appraisal[Witness-scoped appraisal]
    Appraisal --> Memory[Memory and relationship changes]
    Memory --> Candidates[Autonomous candidate scores]
    Order[Validated explicit order] --> Choose[Action selection]
    Candidates --> Choose
    Choose --> Jobs[Shared jobs and reservations]
    Jobs --> World
    Memory --> View[Authorised projection]
    Jobs --> View
    View --> HUD[Client dossier and overlays]
```

The loop closes through actual work, not arbitrary mood text. The projection cannot create facts.

## Transaction boundaries

A social action commits attendance and elapsed work before emitting its fact. The subsequent appraisal
may be scheduled, but its queue entry and source fact are persisted atomically. A crash between the
action and appraisal must not lose the reaction or emit it twice.

Clinical and ability operations reserve goods through the same economy service as ordinary crafting.
A stage commit records spent lots, changed conditions, event IDs, and next stage in one transaction.
No intermediate client-visible success is acknowledged before host commit.

Birth transactions allocate identity, establish parentage, close the pregnancy, and enqueue witnessed
facts together. Estate transactions first fix custody and ownership, then issue transfers; observers
never receive a completed-inheritance event for a rolled-back transfer.

## Scheduling

Keep the public phase ordering stable. Add people work within the admitted base-rule phase rather
than changing `Phase::ALL` to accommodate this milestone.

| Work | Cadence | Fairness and persistence |
|---|---|---|
| Explicit orders and clinical emergencies | Every simulation tick | Same server sequence as other commands |
| Ordinary decisions | Existing staggered cadence | Saved cursor, at most 64 decisions/tick |
| Fact delivery | Bounded every tick | Existing 256 facts/tick cap; preserve source order |
| Births, deadlines, procedure stages | Tick deadlines | Stable deadline/event/entity ordering |
| Education and practice | Scheduled job work | Only actual attendance grants progress |
| Memory decay and lifecycle checks | Calendar boundaries | Saved elapsed-time remainders; no frame-based increments |
| Public notices and institution proposals | Triggered by committed facts | Deduplicate by source event and consumer |

A backlog metric includes oldest due tick, pending count, and processed count. Sustained queue growth
fails qualification even if mean TPS is high. Scarce computation does not justify turning off social
systems for large colonies.

## Background worlds

Retain individual identities, relationships, kinship, health, pregnancies, inventories, and named
livestock. Batch periodic progression only when it gives the same defined result for elapsed time.
Promote the affected region for a birth, surgery, lethal condition, dispute with physical custody,
or ability whose result depends on local position and participants.

Background aggregate ecology can supply environmental inputs, but cannot invent medicine, attendance,
or a successful intervention. A temporarily unavailable participant pauses the relevant activity
with a reason; it is not assumed to have attended while in another world.

## Proposed module boundaries

Extend existing people domains with focused submodules for agency, social knowledge, institutions,
life history, clinical procedures, adaptations, and capabilities. The integrator maps these logical
owners to compliant directories after checking structural governance. Do not make every domain a
new crate or grow one enormous `PeopleState` serialization blob.

Separate records are queried in bounded pages. Derived indexes (household membership lookup,
due-event queues, active conditions) are reconstructed or validated against authoritative records.
Persist scheduler cursors only when required to preserve continuation order.

## Deterministic randomness

Use a saved campaign seed and stable event identity to derive a named random stream for conception,
inheritance, procedure outcome, or ability risk. Each committed attempt consumes one recorded result.
A reconnect, retry, target re-selection, or load cannot reroll that same attempt.
Different consumers do not share an iteration-sensitive global random cursor.
