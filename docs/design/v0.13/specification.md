# v0.13 gameplay specification

Status: proposed requirements for future implementation. See [shared principles](../expansion/principles.md).
Requirement IDs are stable review references. Every rule needs the linked evidence in [validation](validation.md).

## PS-01 — Identity, values, and motives

### Purpose and state

Use v0.11 canonical pawn identity. Attach independently versioned records for background, temperament,
interests, values, capabilities, goals, and relationships. Names and appearance never identify a pawn.
A change of colony, role, species expression, or controlled avatar retains identity and history.

Values use named dimensions and signed integer weights in -1000..1000. Initial dimensions are
care, autonomy, order, discovery, tradition, fairness, prosperity, and ecological stewardship.
They are preferences rather than prohibitions. Species, genes, skin, appearance, and anatomy do
not automatically determine values, religion, morality, or faction allegiance.

A background supplies authored starting experience, interests, and potential contacts. It cannot
create a fabricated kinship link to an unrelated existing pawn. Missing historical contacts are
unresolved narrative references, never live entity IDs allocated solely to satisfy flavour text.

### Decision rules

1. Validate the active explicit order against physical capability, access, resources, and target validity.
2. If valid, continue it before evaluating competing autonomous candidates.
3. If invalid, expose the concrete failure and release only the reservations owned by that action.
4. With no explicit order, generate accessible candidates for needs, work, personal goals, and group goals.
5. Apply the existing work-priority ordering, then bounded urgency, skill, travel, personal, and group scores.
6. Break ties by stable action and target IDs; retain a bounded explanation snapshot.

Urgent needs influence autonomous choice; they do not cancel an executable dangerous player order.
A social or religious objection creates an appraisal and possible later consequences, not a hidden
failure. An unconscious pawn cannot work; a conscious tired pawn may execute an exhausting order.

Candidate scoring is deterministic and local. No LLM is required. The explanation stores contributing
terms, chosen target, evaluated tick, and dominant rejected alternatives, without exposing secret
NPC thoughts to clients lacking inspection rights.

### Goals

Initial goal families: learn a skill, improve a home, maintain a relationship, fulfil a promise,
serve an institution, recover health, and acquire a capability. Each goal has a source, target,
progress measure, expiry or completion condition, and interruption policy.
Institutional goals do not bypass personal access or consume private possessions without authority.

## PS-02 — Facts, knowledge, memories, and relationships

### Event provenance

A committed action emits a fact with event ID, simulation tick, participants, subject, location,
visibility policy, and bounded typed payload. Only committed actions produce authoritative facts.
A rejected theft command is not a successful theft. UI previews produce no memories.

Participants know their own participation. Witnesses need perception at the event location.
Institution notices reach members authorised for the notice. Conversations can transmit a claim
with source and confidence; a rumour is not relabelled as a witnessed event.

Sight, hearing, investigation, and supernatural sensing are separate acquisition methods with
explicit permissions and range. A power that reveals something emits an observation; it does
not silently grant omniscient knowledge of all consequences of the event.

### Appraisal and storage

Personal values, relationships, and context turn facts into appraisals. The same rescue may produce
gratitude in its recipient, admiration in a witness, and resentment in a rival whose own request
was neglected. These are distinct records sharing the same originating fact.

Preserve the existing caps of 64 ordinary directed edges, 128 recent memories, and 32 pinned milestones
per pawn. Family and active partnership ties are durable and survive ordinary-edge eviction.
Merge repeated low-importance experiences with a count and last occurrence; never merge events
whose subjects or consequences differ. Eviction never erases active promises, legal obligations,
parentage, ownership, treatment plans, or capability costs.

### Relationship dimensions

Retain affection, trust, respect, attraction, obligation, and grievance as independent scores.
Friendship labels are derived; romance, kinship, and institutional membership are explicit records.
Retain the existing initial friendship condition: affection >=300, trust >=200, at least three
qualifying episodes. The reverse edge need not meet the same condition.

Rivalry requires repeated conflicting episodes or an explicit unresolved grievance, rather than
one low affinity score. Loyalty is target-specific: a pawn may trust a household, respect a guild,
and distrust the colony council. There is no single global loyalty slider replacing those ties.

Decay is calendar-driven and bounded. Repeatedly focusing a world does not refresh or erase memories.

## PS-03 — Partnerships, households, and shared life

Romance and partnership require living eligible adults and mutual participation. Proposals are
explicit pending records; one party's acceptance does not forge the other's participation.
Player orders cannot directly command another pawn's affection or fabricate consent.
This is a relationship prerequisite, not a general refusal mechanism for work orders.

Household membership is distinct from romance, kinship, and colony citizenship. Room assignments,
shared containers, personal possessions, guardianship, and inheritance directives remain separate.
A partnership does not transfer all property. Separation does not delete children, friendships,
memories, or already-owned possessions.

Moving into a household validates bed/room capacity and access. A rejected move leaves membership
and possessions unchanged. Capacity reduction raises an overcrowding problem; it does not despawn
residents. Household splits create an explicit allocation proposal for shared goods.

Ordinary social activities include conversation, shared meals, recreation, celebrations, care,
mentoring, and collaborative work. They reserve actual participants and places. A cancelled
meeting does not award completion effects.

## PS-04 — Calendar, pregnancy, birth, and aging

The simulation clock is authoritative: 60 ticks/s, 72,000 ticks/day, 30 days/season, 120 days/year.
Human adulthood is 18 biological years =2,160 biological days. A year is not 18 elapsed days.
Store age-at-epoch and epoch tick to represent older founders without negative unsigned birthdays.

Default chronological and biological time advance together. Optional biological-aging multipliers
are 1x, 4x, and 12x; these are proposed UI choices. Apply the selected rate only to future elapsed
simulation time. Display both ages when different. Pausing freezes both; speed settings alter how
many simulation ticks advance, not the relationship between calendar and elapsed ticks.

Pregnancy, treatment, crop growth, cooldowns, and ritual duration use ordinary calendar time.
An aging multiplier does not accelerate gestation or infection. Accumulate fractional age increments
with persisted integer remainders; truncating each small tick batch must not slow aging.

### Family planning

Eligible adult partners can have an explicit household family-planning policy: avoid, allow, or seek.
Default new households to avoid until configured. This prevents a newly added subsystem from silently
changing an imported campaign's population. Adoption and recruitment remain available independently.

Pregnancy uses a scheduled progression with conception provenance, gestational elapsed ticks,
clinical observations, expected delivery, and any active condition. Base human gestation is proposed
at 90 calendar days; species definitions may provide different explicit durations.

Successful conception commits once using deterministic seeded evaluation at a bounded daily cadence.
Retries or reconnects cannot roll again. Family-planning changes stop future attempts, not rewrite
an existing pregnancy. Clinical events are game abstractions, not real-world medical guidance.

Birth allocates one canonical identity per newborn, links parentage and guardianship, records an
age epoch, and transfers a scheduled pregnancy to its outcome exactly once. Multiple births are
an explicit definition outcome, not an incidental loop duplication.

If a parent dies or travels, pregnancy remains attached to the pregnant pawn and uses their current
world's medical context. No new child is spawned in the abandoned world. Unobserved births promote
the relevant region to sufficient simulation detail before committing the outcome.

### Life stages

Initial human stages: infant 0–2 years, child 2–12, adolescent 12–18, adult 18–65, elder 65+.
Adolescents remain ineligible for romance and hazardous autonomous work. Species can define stages,
but adult eligibility is a single shared derived property used by all systems.
Natural mortality is a visible scenario setting. Preserve imported settings; new survival presets
enable aging-related conditions. Crossing an age threshold alone must not arbitrarily kill a pawn.

## PS-05 — Education, apprenticeship, and elder care

Education consumes instructor time, learner attendance, suitable space, and optional materials.
It produces skill experience and curriculum progress, not automatic mastery at a birthday.
Classroom, reading, supervised practice, and apprenticeship are distinct learning activities.

Children autonomously select care, play, learning, and safe household assistance. Hazardous mining,
machine operation, combat assignments, vehicle driving, and clinical experimentation are excluded
from their autonomous work candidates. No policy silently ages them into eligibility.

An elder may mentor while receiving mobility support and clinical care. Work capability derives
from actual conditions and adaptations rather than the label elder alone. Inaccessible classrooms
or unavailable carers create explained unmet needs, not instant institutional success.

## PS-06 — Institutions, governance, and disputes

Institutions have named purpose, charter, members, roles, treasury/container rights, premises,
scheduled activities, proposed policies, and goals. Initial families: council, guild, school,
clinic, faith community, and mutual-aid association.

Membership does not transfer colony ownership. A role grants only the permissions defined by its
charter. Joining a guild does not authorise taking every member's private tools.

Player-controlled colonies receive proposals for policy changes and expenditure above delegated
budgets. Institutions can act autonomously inside accepted mandates. An NPC faction can use the
same machinery under its own deterministic authority without granting a client control over it.

Rules describe conduct, reporting, jurisdiction, and permitted remedies. They do not convert every
violation into universal knowledge or immediate arrest. A dispute requires a reported claim,
evidence/provenance, involved parties, proposed resolution, and a committed outcome.

Remedies include apology, mediation, restitution, revised access, or authorised detention.
Restitution is an actual goods transaction. Detention uses physical custody, space, food, care,
and release conditions; it is not a boolean that teleports or erases a person.

Dangerous feasible explicit orders remain executable. A player may order an action contrary to
institutional policy and receive social consequences. Institutional disapproval cannot remove
player agency by secretly rewriting the command queue.

## PS-07 — Faith, culture, and shared practice

A tradition defines teachings, values, practices, permitted roles, gathering needs, and appraisals.
Individuals can agree with some teachings and disagree with others. Commitment and participation
are distinct from knowledge of a doctrine.

Practices require real time, space, participants, and optional consumables. A festival reserves goods
before consumption. Cancellation releases unspent supplies and creates an appropriate incomplete
activity result rather than a completed-festival reward.

Conversion is a process of exposure, reflection, conversation, and an explicit adoption decision.
Coercive policy may create resentment or superficial compliance; it must not silently overwrite
conviction. Dissent and departure preserve personal history and relationships.

Belief is not hard-wired to an objective magic engine. Traditions may interpret phenomena differently.
A nonreligious scholar can learn an eligible ability; a devout pawn may have no special capability.

## PS-08 — Surgery, prosthetics, and augmentation

Build on v0.12 anatomy and clinical conditions. A body has stable part identifiers, functions,
injuries, implants, and capacity modifiers. Replacing a hand modifies the hand's functions and
related work, not unrelated memories or citizenship.

Treatment plans identify clinician, patient, procedure, consent/policy prerequisite, bed/station,
supplies, reserved time, expected outcomes, and interruption stages. Explicit player authority
operates within the game's clinical authorisation rules; missing supplies or incompatible anatomy
are explained validation failures.

Plan phases: assess, reserve, prepare, operate, stabilise, rehabilitate, complete or fail.
Consumables commit at named milestones. Cancelling after an incision is not a full refund or an
instant restoration of the original limb. A disconnect does not cancel a server-owned procedure.

Functional prostheses, sensory aids, filtration implants, reinforced limbs, neural interfaces,
and rehabilitation supports are initial families. Each has acquisition, installation, maintenance,
compatibility, and failure rules. Mechanical enhancement can introduce energy or service demand.

## PS-09 — Genetics and adaptation

Represent genes as bounded definition-keyed inherited loci and acquired expression modifiers.
Initial maximum expressed adaptations per base pawn is 16; mods can declare supported alternative
budgets at package admission, not allocate unbounded state during a tick.

Each locus has two inherited allele slots for the base sexual inheritance model. Parent selection
and inheritance outcomes use a persisted event seed. Species with different reproduction use an
explicit alternate definition, not implicit assumptions based on appearance.

Adaptations modify capabilities, tolerances, metabolism, or perception. Every beneficial adaptation
has an authored cost, limitation, or incompatibility. No gene directly sets morality or faith.

Interventions use a manual laboratory chain available in this release. Analysis reveals permitted
information; an intervention requires a recipe, clinical operation, compatible target, and materials.
Somatic modification does not become heritable unless the definition explicitly declares a
heritable intervention and the player is shown that consequence.

Inherited genotype and current expression are separately inspectable. Disabling or removing a
mod cannot silently erase a genotype; missing definitions enter compatibility recovery.

## PS-10 — Supernatural abilities

All eligible pawns use the same access rules: aptitude, discovery, training, prerequisites, resource
availability, and current condition. Hero status is not a universal entitlement.

Abilities define target classes, range, line-of-effect, preparation, cost commit point, duration,
cooldown, recovery, side effects, and counters. Training requires actual work and study resources.
A ritual can combine participants, but each participant must be reserved and present at its stage.

Initial disciplines: perception, warding, restoration, and local translocation. Ability names and
mechanics remain original to Noumena. Cosmetic flashes are never the only proof of effect.

Restoration improves a defined clinical condition; it does not duplicate removed organs or remove
all disease without an explicit costly rule. Translocation moves an existing entity and its custody
atomically. It cannot traverse worlds without the v0.11 transfer service or evade destination
capacity and ownership. Base v0.13 translocation is same-world only.

Counters include interrupted concentration, barriers, range, inaccessible targets, depleted focus,
and authored counter-abilities. Failure before commitment releases resources; failure after a
committed cost follows the ability's stated consequence, without retry rerolls.

## PS-11 — Death, inheritance, and succession

Death emits one event, releases active work reservations, ends biological progression, and retains
identity, kinship, memories, deeds, and possessions pending estate processing. It does not despawn
all personal history or transfer assets between unrelated colonies.

An estate records owned goods and unresolved obligations. Default order: settle committed custody,
preserve jointly owned shares, apply valid authored directives, then household succession policy.
Unowned or disputed goods remain in a visible estate container until resolved. Do not guess ownership
from proximity or friendship. A deceased borrower does not own the borrowed tool.

The player selects an eligible surviving controlled pawn as avatar successor. This changes control,
not personality, age, capabilities, or property ownership. The colony remains playable without an
active avatar while selection is pending.

## PS-12 — Cross-cutting obligations

Every system exposes an explanation and a mod surface. No logic is disabled above 64 residents.
Scheduling must be fair with bounded work and persisted cursors. Full queues must backpressure
producers or defer explicitly; they cannot silently discard births, clinical effects, or promises.

NPC privacy and multiplayer permissions apply to queries as well as commands. Hidden conviction
cannot leak through a tooltip or unrestricted debug projection. Authorised developer diagnostics
must be visibly distinct from ordinary play.

All irreversible outcomes persist event IDs and committed costs. Background and foreground paths
share authoritative records; switching focus cannot accelerate education, heal wounds, or reset
cooldowns. See [compatibility](compatibility.md) and [validation](validation.md).
