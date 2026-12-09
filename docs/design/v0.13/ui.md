# v0.13 UI, feedback and explanations

Extend the existing dossier and colony drawers. Preserve the current art direction, remappable input,
UI scaling and keyboard access. These are functional layouts for future implementation, not new artwork.

## Resident dossier

```text
Asha • household: River House • current world: Hearth
Age 27 chronological / 29 biological • active aging rate: 4x
Activity: delivering dressings to clinic [Why?] [Show destination]
Tabs: Overview | Relationships | Family | Health | Beliefs | Learning | Abilities
Current blockers: prosthesis calibration due; classroom access unavailable
```

The displayed ages are illustrative. The actual values come from authoritative age state. A rate
change does not rewrite earlier chronological age. Selection remains attached to entity ID after
sorting, recruitment, death, travel, or a new avatar selection.

## Why this action

Show the evaluated tick, selected action, work priority, urgency, skill, travel cost, personal goal,
and group commitment. Link to relevant public/authorised memories. Show no more than three rejected
alternatives initially, with bounded pagination for deeper inspection.

A valid explicit order displays `Following your order` and its consequences. Do not present religious
objection as missing authority. A blocked action names the exact unreachable target, missing supply,
capacity, or physical condition and provides a navigation action to the relevant panel.

## Relationships and knowledge

Use a directed relationship view: Asha's trust in Bram is not Bram's trust in Asha. Friendship labels
are supplemented by dimensions and remembered causes. Distinguish witnessed, told, inferred, and
unknown information with text/icons, not colour alone. An allegation is visibly different from a
confirmed event. Private NPC information is absent, not represented by leaked hover text.

## Family and household

Family tree shows durable kinship after death. Household membership, guardianship, partnership,
and shared property are separate sections. Family-planning choices display avoid/allow/seek and
who is affected. Pregnancy uses a calendar timeline. Accelerated aging has an explicit explanation
that pregnancy remains on calendar time.

Show capacity, beds, shared stock, private goods, and pending changes. A move or separation preview
lists proposed transfers and unresolved items before commitment. Never imply that romance transfers
property or authority automatically.

## Health and interventions

Anatomy view identifies part, condition, functional effects, current treatment, and available procedures.
Compare before/after capacities, risks, supplies, clinician availability, and recovery requirements.
Show the irreversible stage and spent costs during operations. Interrupted procedures provide recovery
choices appropriate to their stage rather than a generic Cancel button promising full restoration.

Genetics view separates inherited loci, expression, and acquired modifications. Show heritability and
trade-offs. Capability view separates discovered, training, learned, unavailable, preparing, and cooling
down. Target previews explain range, access, capacity, and counters without spending resources.

## Institutions and beliefs

Institution drawer includes charter, members/roles, delegated budget, premises, schedule, activity
history, goals, and proposals. Each policy shows who can approve it and which actual resources it uses.
Belief view separates personal values from institutional doctrine and recent practices. Dissent is
an explainable state, not a red error marker demanding player correction.

## Notifications

| Priority | Examples | Behaviour |
|---|---|---|
| Immediate intervention | Clinical interruption, missing caregiver at critical event | Persistent actionable alert |
| Significant life event | Birth, death, partnership, life-stage transition | Event card with dossier link |
| Decision required | Estate dispute, institution budget proposal | Inbox item with authority and cost preview |
| Routine progress | Lesson completion, minor friendship improvement | Batched log entry, configurable display |

Deduplicate by event ID. Reconnect does not replay every historical birth or death as a new alert.
Notification filtering affects presentation, not simulation or event persistence.

## Accessibility and multiplayer

Every graph has a readable list/table alternative. Keyboard focus order follows the visible workflow.
Use localised keys with typed arguments for names, numbers, dates, reasons and plurals. Do not bake
English sentences into saved facts. A client losing authority closes or redacts private panels without
changing their authoritative state. Developer diagnostics are explicitly labelled and permissioned.

## UI acceptance

A playtester can explain an action, form a household, assign teaching, schedule treatment, inspect an
adaptation, train an ability and resolve an estate without a console or source knowledge. Screenshots
alone are insufficient; qualification records the input sequence and resulting server state.
