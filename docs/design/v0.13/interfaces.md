# v0.13 proposed interfaces and mod contracts

These are conceptual SDK contracts for future implementation. Existing types in
`schema/settlement/people` remain compatibility inputs. No Rust signature or wire layout below
is claimed to exist. Integrator-owned contract amendments precede dependent code work.

## Records and ownership

| Record | Required information | Owner / invariant |
|---|---|---|
| AgeState | Pawn, epoch tick, chronological age, biological age, rate, remainder | People; age cannot jump on rate change |
| PersonalProfile | Background, values, interests, temperament, active goals | People; separate from biology and belief |
| DecisionExplanation | Pawn, tick, selected candidate, reason terms, rejected alternatives | Derived bounded view; never authoritative action |
| Observation | Source event, observer, method, tick, claim confidence | Knowledge; hidden facts require acquisition |
| Commitment | Parties, subject, due tick, status, source authority | Social; survives memory eviction |
| HouseholdPolicy | Membership, private/shared custody, guardians, planning policy | Household; revision checked |
| Pregnancy | Parent, conception event, elapsed ticks, outcome seed, stage | Clinical/lifecycle; travels with parent |
| EducationPlan | Learner, instructor, curriculum, attendance, progress | Learning; progress requires actual work |
| InstitutionCharter | Kind, roles, delegated permissions, budget, premises | Institution; no implicit colony ownership |
| Dispute | Claim, jurisdiction, evidence refs, proposed remedy, committed outcome | Institution; allegation separate from finding |
| AnatomyState | Body plan, part IDs, conditions, functions, implants | Clinical; stable part references |
| Procedure | Patient, clinician, definition, stage, costs, reservations, outcome seed | Clinical; stage commitment idempotent |
| Genotype | Loci, alleles, source parent/intervention, definition versions | Biological; inherited state distinct from expression |
| Expression | Active adaptations, modifiers, incompatibility reasons | Derived/versioned biological state |
| Capability | Known definition, training, prerequisite state, readiness | People; hero flag not universal access |
| AbilityInvocation | Actor, target, stage, cost receipt, effect event, cooldown | Action system; one invocation one effect |
| Estate | Deceased, owned shares, borrowed items, directives, disputed lots | Ownership service; no proximity-based allocation |

## Proposed commands

All commands use v0.11's authenticated envelope and expected revisions where mutable targets are
involved. Client-provided event outcomes, ages, medical success, or trust scores are never trusted.

| Command family | Intent fields | Validation / committed result |
|---|---|---|
| SetPersonalSchedule | Pawn and authored activity windows | Controller, valid windows; changes future scheduling |
| ProposeHouseholdChange | Household, members, room/container assignments | Membership authority, access, capacity; proposal or rejection |
| RespondToPartnership | Proposal, participant response | Adult eligibility, participant authority; retain both responses |
| SetFamilyPlanning | Household/participants, avoid/allow/seek | Eligible adults and policy authority; future attempts only |
| AssignLearning | Learner, curriculum, instructor, optional room | Eligibility and access; creates plan, not instant XP |
| ProposeInstitutionPolicy | Institution, policy, budget, goals | Role/colony authority; proposed revision |
| ResolveDispute | Dispute, remedy, resource references | Jurisdiction and evidence; actual remedy transaction |
| SchedulePractice | Institution, practice, venue, time, budget | Delegated access and resource reservation |
| AdoptTradition | Pawn, tradition, proposal reference | Authored eligibility; change affiliation without rewriting values |
| ScheduleProcedure | Patient, clinician, procedure, compatible supplies | Anatomy, station, authorisation; staged clinical job |
| StudyAdaptation | Specimen/knowledge reference, researcher, laboratory | Discovery and inputs; unlocks analysis information |
| ScheduleIntervention | Patient, adaptation, heritability selection | Explicit definition support; staged intervention |
| TrainCapability | Pawn, capability, instructor/station | Prerequisites and supplies; training job |
| InvokeAbility | Actor, ability, typed target, expected target revision | Range/cost/ownership/counters; invocation receipt |
| ResolveEstate | Estate, allocation proposal | Ownership and directives; conserved goods transfer |
| SelectSuccessor | Eligible controlled pawn | Colony control and living eligibility; avatar reference change |

## Events

Committed events include ObservationAcquired, MemoryAppraised, RelationshipChanged,
PartnershipActivated, HouseholdChanged, PregnancyStarted, BirthCommitted, LifeStageChanged,
LearningCompleted, InstitutionPolicyCommitted, DisputeResolved, PracticeCompleted,
ProcedureStageCommitted, AdaptationChanged, AbilityResolved, DeathCommitted, EstateTransferCommitted.

Events contain typed arguments and definition IDs, not preformatted English. Each consumer stores
its processed event watermark or equivalent deduplication record. Different appraisals can reference
one source event; they must not allocate new source events to make retries appear independent.

## Queries and privacy

Provide bounded pages for dossier sections, household members, institution rosters, active clinical
plans, family trees, beliefs, capabilities, and estate contents. Stable IDs plus revisions drive UI
selection. A query response records snapshot tick and access scope.

A colony controller can inspect their controlled residents' simulation explanations. Other colonies
receive only public, observed, or explicitly shared information. Query permission and command permission
are separate checks. Pagination must not expose records removed from the caller's access scope.

## Definition surfaces

Mods may add backgrounds, value dimensions, social actions, appraisal rules, institutions, curricula,
traditions, body plans, conditions, procedures, adaptations, abilities, and presentation panels.
Definitions declare prerequisites, costs, targets, outcomes, counters, lifecycle handlers, and limits.
Admission validates reference closure and cycles in progression where cycles are forbidden.

Base content uses the same definitions. Rule hooks may extend appraisal or capability behaviour through
the public host, but cannot directly access private client state or bypass resource transactions.
Each hook declares bounded work and output size. Failure rolls back its transaction with diagnostics.

## Extension examples

- A mod adds a mutual-aid institution with a new relief practice; it reserves food through existing goods APIs.
- A mod adds amphibious physiology; it changes exposure/navigation eligibility without selecting religion.
- A mod adds a perception discipline; it emits acquired observations through the normal knowledge boundary.
- A mod adds a prosthesis; its body-slot compatibility and maintenance recipe are validated at admission.

## Errors and recovery

Use localisable reason IDs with typed arguments: NoAuthority, InvalidParticipant, NotAdult,
NoCapacity, MissingSupplies, IncompatibleAnatomy, MissingDiscovery, OutOfRange, NoLineOfEffect,
AlreadyCommitted, StaleRevision, DefinitionUnavailable, QueueBackpressure, and TargetUnavailable.
The exact shared enum/namespace is integrator-owned; these meanings must remain represented.
A rejection never emits a completed action fact or consumes an uncommitted resource.
