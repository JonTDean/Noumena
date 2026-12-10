# v0.13 — People & Society: dossier

Status: **planned; documentation only**. Prepared 2026-12-09.
This packet specifies future gameplay. It does not certify existing implementation or tests.

## Intended experience

Residents are recognizable people. They remember concrete experiences, care about particular
people and places, pursue personal goals, and participate in institutions. Their shared culture
creates reasons to build schools, clinics, meeting halls, workshops, and gathering places.
Their biology, learned abilities, and equipment shape what they can do without prescribing
what they believe. The same systems apply to the player-controlled avatar, ordinary residents,
visitors, and eligible NPCs.

The player can discover why someone acts, intervene with a valid order, and observe the resulting
consequences. A disagreement never silently overrides an explicit command.

## Read in this order

1. [Expansion index](../expansion/README.md), [principles](../expansion/principles.md),
   [shared contracts](../expansion/contracts.md), and [decisions](../expansion/decisions.md).
2. [Specification](specification.md): product rules and requirements `PS-01`–`PS-12`.
3. [Architecture](architecture.md) and [interactions](interactions.md): authority and dependencies.
4. [Workflows](workflows.md), [lifecycles](lifecycles.md), and [UI](ui.md): actual play and recovery.
5. [Interfaces](interfaces.md), [content](content.md), and [compatibility](compatibility.md).
6. [Validation](validation.md), [delivery](delivery.md), and [future workplan](../plans/2026-12-09-v0.13.md).
7. [Milestone expectations](../../versions/v0.13.md).

## Entry and exit

Entry requires v0.11's canonical identities, goods, clock, commands, and host integration, plus
v0.12's rooms, food, basic anatomy, healthcare, resources, and environmental consequences.
Standalone social models are not a substitute for either prerequisite.

Exit means a player can raise a household, establish an institution, watch explainable relationships
form, resolve a dispute, provide advanced care, develop an adaptation, and train an ability using
obtainable resources. All of this survives save/load, world travel, and multiplayer reconnects.

## Scope map

| Requirement | Capability | Primary proof |
|---|---|---|
| PS-01 | Identity, values, motives, explainable decisions | S13-01 |
| PS-02 | Facts, knowledge, memory, relationships | S13-02 |
| PS-03 | Partnerships and households | S13-03 |
| PS-04 | Calendar, pregnancy, generations | S13-04 |
| PS-05 | Education and elder care | S13-05 |
| PS-06 | Institutions, rules, disputes | S13-06 |
| PS-07 | Faith, culture, dissent | S13-07 |
| PS-08 | Advanced care and augmentation | S13-08 |
| PS-09 | Genetics and adaptation | S13-09 |
| PS-10 | Supernatural learning and abilities | S13-10 |
| PS-11 | Death, inheritance, succession | S13-11 |
| PS-12 | Visibility, persistence, modding, scale | S13-12 |

## Explicit boundaries

Science fantasy is the setting; supernatural phenomena can be real without establishing every
tradition's claims as objective truth. Power is neither a reward for one correct religion nor
restricted to heroes. Genetics is a bounded gameplay trait model, not molecular biology.

Space/orbit, full industrial automation, and a second UI framework are excluded. v0.14 automates
manual chains established here; it must not supply a hidden prerequisite for this milestone.
All numeric content values are proposed initial game defaults, not biological or medical advice,
measured balance, or assertions about currently shipped behaviour.
