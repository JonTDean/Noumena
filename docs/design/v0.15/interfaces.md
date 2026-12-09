# v0.15 proposed interfaces

These are future contracts. Their concrete codec revisions must be selected against the qualified integration base. Existing shared commands and definitions remain authoritative.

## Definition types

| Definition | Required fields / relationships |
|---|---|
| ResearchDefinition | ID, prerequisites, material/work requirements, station capabilities, evidence, unlocks, explanation |
| AmbitionDefinition | ID, eligibility, milestone graph, observation predicates, rewards, repeat policy, presentation |
| MilestoneDefinition | ID, measurable criteria, duration where relevant, reset/maintenance policy, receipt type |
| ScenarioDefinition | ID, starting actors/goods, world generation parameters, rules, known content, lessons, optional ambitions |
| TutorialDefinition | ID, eligibility, steps, valid targets, actual completion predicates, skip/recovery transitions |
| CodexEntry | ID, localisation keys, mechanics references, discovery visibility, related reasons/controls |
| DashboardDefinition | ID, admitted query sources, columns, filters, scoped actions, explanation hooks |
| ContentManifest | namespace, dependencies, capabilities, schema revisions, assets, localisation, attribution |

## Runtime state

`AmbitionProgress` stores colony/owner, definition revision, milestone states, evidence watermarks, durations and receipt IDs. `TutorialProgress` stores player/colony context, lesson revision, completed steps and resumable target identity. Neither contains a second inventory.

`ForecastResult` includes source revision, observed interval, horizon, assumptions, estimated range, missing inputs and expiry. Forecasts cannot be submitted as authority to debit resources.

`ValidationReport` includes package hash, validator revision, severity, definition/field path, reason and repair guidance. A validation report describes a specific artifact; editing invalidates it.

## Commands

- Select or untrack ambition; no command can set completed progress directly during normal gameplay.
- Accept, skip or review tutorial; world actions remain ordinary domain commands.
- Change authorised world setting with expected revision and effective boundary.
- Request explicit creative creation/destruction under a permitted mode, with receipts.
- Start isolated scenario preview from a validated package.
- Export package to a local artifact; publishing is separate.

## Queries and facts

Queries expose ambition status, evidence links, research blockers, tutorial eligibility, content reverse dependencies, dashboard summaries, forecasts and compatibility reports. They use existing permission and pagination rules.

Facts include `ResearchUnlocked`, `MilestoneSatisfied`, `AmbitionCompleted`, `LessonOutcomeObserved`, `WorldSettingChanged`, `PackageValidationCompleted`, and `SaveOutcome`. Domain facts retain their original IDs; observers do not manufacture duplicate production events.

## Modding acceptance

A sample package adds a crop-to-cloth chain, a guild institution, a related research project, an industry ambition, a tutorial lesson, and a dashboard section. Another adds a discovery scenario using existing sites and an original ability. Both load through normal admission, use localisation and assets, persist progress, and require no engine source edits.

## Validation rules

Reject unknown required definitions, duplicate IDs, invalid graph edges, unbounded predicates, unauthorized query sources and rewards with no explicit source policy. Optional presentation fields may use documented defaults. Required gameplay data never falls back to a guessed definition.

## Version compatibility

An ambition definition update needs a documented progress migration. Existing immutable completion receipts retain the original definition revision. Tutorial revision changes can map completed equivalent steps or restart only guidance; they cannot repeat world rewards or undo player work.
