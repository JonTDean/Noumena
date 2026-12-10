# v0.13 interaction contracts

Each row identifies a dependency, not merely a thematic connection. `PS-*` requirements are defined
in [specification](specification.md); `S13-*` cases are defined in [validation](validation.md).

## Producer and consumer matrix

| Trigger / producer | Consumer and state change | Resources and timing | Player feedback / failure | Proof |
|---|---|---|---|---|
| Rescue completed by clinical jobs | Social appraisals change trust and gratitude | Fact after patient reaches safe custody | Dossier shows rescuer and witnessed cause; no award on failed rescue | S13-02 |
| Meal served by economy | Household social activity and needs | Real food lots consumed at serving | Shared-meal entry; shortage cancels missing servings | S13-03 |
| Room becomes inaccessible | School, clinic, household schedules | Existing leases released or redirected | Named blocked room and affected activities | S13-05 |
| Valid explicit order conflicts with belief | Agency continues; appraisal records conflict | No extra command delay or fabricated cost | Order executes; value-conflict consequence visible | S13-01 |
| Calendar crosses birthday | Life-stage and eligibility queries | Persist age remainder and event once | Birthday/stage notice; no duplicate after resume | S13-04 |
| Household seeks child | Reproduction scheduler | Eligible participants and seeded daily attempt | Policy and timing visible; missing eligibility explained | S13-04 |
| Birth commits | Identity, kinship, guardianship, care | One canonical child and care demand | Newborn dossier; no parallel background duplicate | S13-04 |
| Institution requests materials | Economy and authority service | Limited delegated budget and actual reservation | Pending proposal or fulfilment status | S13-06 |
| Theft witnessed or reported | Dispute system | Source claim and evidence provenance | Separate allegation from finding; no omniscient punishment | S13-06 |
| Festival scheduled | Places, economy, social jobs | Room, attendance, goods and time | Preparation list; cancellation refunds only unspent inputs | S13-07 |
| Tradition adopted | Beliefs and memberships | Explicit adoption record at committed tick | Shows changed affiliation and retained personal values | S13-07 |
| Limb injury | Anatomy capacities and care planner | Functional loss, clinician and station requirements | Injury and affected work shown; no unrelated skill wipe | S13-08 |
| Prosthesis installed | Anatomy and maintenance | Actual implant consumed; old part retained if yielded | Capacity change and service demand visible | S13-08 |
| Genetic intervention commits | Genotype/expression and physiology | Reagents, procedure, compatible locus | Benefit, trade-off, and heritability shown | S13-09 |
| Ability study completes | Capability access | Study labour, focus exercises, authored materials | Unlock notice without granting free resource refill | S13-10 |
| Local translocation | Navigation and custody | Source entity, valid destination, ability cost | Same entity arrives; blocked target rejects before move | S13-10 |
| Pawn dies | Jobs, family, estate, avatar control | Release leases; preserve owned goods | Death, estate, and succession are separate notices | S13-11 |
| Gate transfer commits | All attached people records | Same identity and carried possessions | No loss of pregnancy, promises, or cooldown | S13-12 |

## Worked chain A — Care becomes loyalty

```mermaid
flowchart TD
    A[Workshop accident] --> B[Clinical rescue job]
    B --> C{Safe custody committed?}
    C -->|No| D[Failure reason and continuing injury]
    C -->|Yes| E[Rescue fact]
    E --> F[Patient gratitude]
    E --> G[Witness respect]
    F --> H[Future personal-goal score]
    G --> I[Institution reputation]
    H --> J[Volunteer for later care]
```

The patient's gratitude does not transfer ownership, require romance, or guarantee loyalty forever.
A rival witness can admire competence without becoming a friend. If the rescuing pawn later harms
the patient, that later experience is independently remembered.

## Worked chain B — Festival competes with industry

1. A faith institution proposes a festival and names a room, attendance window, and food budget.
2. The player accepts the delegated expenditure and schedule.
3. Economy reserves meals from shared stock, never a private container without access.
4. Work scheduling offers attendance to eligible free residents; explicit mining orders remain active.
5. The festival consumes only served meals and records actual attendees.
6. Participants appraise the occasion differently based on values and relationships.
7. Industry reports reduced available labour; it does not silently mark recipes complete.
8. Cancellation preserves unserved food and emits an incomplete-event result.

## Worked chain C — Biological adaptation supports exploration

A cold-sensitive resident studies a discovered adaptation, obtains laboratory analysis, and chooses
a trade-off: greater cold tolerance with increased caloric demand. The manual laboratory consumes
reagents and clinical work. New physiology affects exposure and food planning. Future tundra travel
is easier but food logistics are more demanding. The genome does not dictate allegiance or belief.

## Worked chain D — Institution versus personal interest

A skilled engineer wants to finish a private home. Their guild requests a communal bridge; their
household needs medicine. The autonomous candidate list compares category priority, urgency,
capability, travel, personal interest, and commitments. The explanation shows the winning candidate.
An explicit bridge order supersedes this choice if physically executable. A later unmet household
need can create resentment without retroactively cancelling the bridge command.

## Worked chain E — Bereavement and continuity

Death stops the deceased's actions and opens an estate. A partner receives a witnessed or communicated
notice, not instantaneous universal knowledge. Grief affects eligible autonomous choices. The household
retains its lawful shared property; borrowed goods return to their owner. Avatar succession chooses a
living controlled resident without granting the deceased's skills or age.

## Dependency export to v0.14

Industry consumes clinical and laboratory recipe definitions, skilled labour, maintenance needs,
institution demand, and transport eligibility. It must not invent a second implantation or genetic
system. Faction diplomacy consumes relationships and institution notices through authorised projections,
not raw private memories. Anomaly systems may emit observations and expose study definitions;
they may not set arbitrary convictions directly.

## Dependency export to v0.15

Campaign ambitions consume durable achievements with event provenance: a school actually educated
students; a clinic actually completed care; an institution actually fulfilled commitments. Tutorials
use ordinary commands and explain real reasons. They must not create a special simplified social
engine whose rules differ from the main campaign.
