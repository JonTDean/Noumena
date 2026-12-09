# v0.13 persistence, multiplayer and compatibility

This design consumes [shared compatibility rules](../expansion/contracts.md). It does not change
runtime versions or save files during the documentation task.

## Import policy

Begin from a qualified v0.11/v0.12 canonical state. Preserve v0.10 import through that migration chain.
The integrator must re-pin actual schema versions rather than infer them from game milestone numbers.

| Existing state | Proposed handling |
|---|---|
| PW01 pawn and old settlement resident | Use v0.11 provenance mapping; never join by name |
| Existing directed social edge | Preserve dimensions and timestamps; derive new labels |
| Kinship or partnership | Preserve durable identities and participation evidence |
| Old birth day / adult threshold | Use v0.11 age-at-epoch migration; do not blindly multiply mod values |
| Existing health scalar | Preserve known injury/health semantics; do not invent specific amputations |
| No genetics record | Create baseline species genotype with explicit default provenance |
| No abilities record | Start undiscovered/untrained; do not grant powers on upgrade |
| No institution charter permissions | Preserve membership; default to no newly delegated spending |
| No family-planning policy | Default avoid; retain existing pregnancy if present |
| Missing content definition | Actionable package/migration error; preserve original save |

Known base-game age bugs are corrected by schema/provenance rules. A mod intentionally defining
18-day adulthood must not be converted as though it were the human base definition. Existing adult
and elder stages remain valid; inferred dates are labelled inferred, not fabricated history.

## Durable state

Persist canonical IDs, relationships, memories, commitments, observations, family links, age epochs,
clinical stages, pregnancy state, biological definitions, learning progress, capability readiness,
ability invocations, institution charters, disputes, estates, reservations, receipts and due-event queues.
Save deterministic random results once attempts commit. Derived indexes can be rebuilt with verified
stable order. Never save a pointer into a live UI roster as a family or medical target.

## Mid-action recovery matrix

| Save point | Required resume outcome |
|---|---|
| Conception attempt committed | Same pregnancy and outcome seed; no second roll |
| Delivery allocating identity | One child per recorded outcome; parentage committed once |
| Surgery before cost commitment | Same reservations; cancellation releases unspent supplies |
| Surgery after irreversible stage | Same anatomy and spent costs; resume stabilisation |
| Ability committed but effect queued | Exactly one effect or authored counter result |
| Festival prepared but not served | Supplies remain reserved, not consumed twice |
| Estate partially settled | Completed transfers stay completed; pending shares remain visible |
| Family in gate transit | Same IDs, pregnancy, conditions, cooldowns and possessions arrive |

## Multiplayer authority

Clients never assign successful outcomes, age increments, family links, or relationship deltas directly.
Authorise against controlled colony/pawn and delegated institution role. Co-op users share only the
permissions the server grants; separate colonies cannot alter each other's households through guessed IDs.

Requests carry sequence/idempotency information and expected revisions. A stale proposal response
returns its failure and current authorised state, not a last-write-wins overwrite. Reconnect obtains
current operation stages and new event notifications after the acknowledged watermark.

## Knowledge isolation

Snapshots filter personal, household, institution and faction information independently. Public
membership does not imply access to private medical or conviction records. Pagination cannot retain
old access after a permission change. Secret facts do not leak through error wording that confirms
an unknown diagnosis or hidden relationship; use an unauthorised response before detailed validation.

## Background continuity

The shared simulation clock drives all worlds. Persist elapsed-time remainders and scheduled deadlines.
No offline wall-clock catch-up occurs when the server was stopped. During live background operation,
consequential events use detailed records and sufficient regional simulation. A transfer cannot make a
child younger, reset a procedure, avoid an estate debt, or create a new random outcome.

Deterministic replay claims compare the same commands, packages, seed, and tier schedule. They do not
claim identical incidental movement under intentionally different detail-tier schedules.

## Mods and removal

Preserve admitted API 1.0 access through the v0.11 write adapters. New fields remain untouched when an
old layout cannot represent them. Adding a tradition or ability requires definition registration,
reference validation, UI metadata and declared migration behaviour.

A missing clinical or genetic definition cannot be replaced with a generic success. Offer an actionable
recovery report naming the missing package and affected records. Keep original bytes and never overwrite
the only copy during migration. Content disablement may require completing/cancelling active operations
under the old package before exporting a compatible save.

## Compatibility evidence

Use fixtures with living and dead relatives, an active pregnancy, a disputed estate, a prosthesis,
a learned ability on cooldown, a pending festival, and a traveller. Compare preserved semantic facts
across schema migration and deterministic continuation hashes within the new schema. These are separate
checks; changed game rules do not promise identical old/new whole-world hashes.
