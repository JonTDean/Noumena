# v0.15 UI, onboarding and explanation requirements

## Information hierarchy

The game should answer three questions in order: what is happening, why, and what can the player do? Every dashboard and alert follows that order. Implementation terms such as component codec, request watermark or package quota appear only in technical diagnostics, not ordinary gameplay copy.

## Campaign start

Show preset description, world conditions, initial people and possessions, enabled pressures, aging setting, optional ambition suggestions and compatibility warnings. The confirmation screen is a readable summary, not a hidden list of toggles. Local accessibility preferences are available before embark.

## Ambition journal

```text
Prosperity • Tracked
Current milestone: A secure year
Progress: 42 / 120 calendar days
Maintained: shelter, food supply, clean water
Needs attention: clinic capacity
[Inspect residents] [Inspect clinic] [View criteria] [Untrack]
```

This is a presentation sketch. Actual values come from authoritative progress and queries. Historical completed milestones remain visible beneath current maintenance status.

## Research view

Show unlocked, researching, available and blocked nodes with distinct shapes/text. Selecting a blocked project explains missing knowledge, materials, stations or evidence separately. Provide a reverse path from a desired building to its research and inputs. Layout must remain navigable for modded graphs without fixed pixel coordinates.

## Dashboard requirements

| Dashboard | Essential columns | Primary drill-down |
|---|---|---|
| Resources | available, reserved, incoming, consumption, estimate horizon | Actual lots and sources |
| Production | target, completed, blocked time, reason | Station/order |
| Transport | service, vehicle, cargo, delay, next stop | Route and custody |
| Health | condition, urgency, caregiver, supplies, recovery | Patient and treatment |
| People | needs, work, household, current reason | Dossier and relationships |
| Institutions | members, roles, resources, goals, disputes | Group decisions |
| Diplomacy | party, stance, agreements, obligations, expiry | Treaty or contract |
| Worlds | residents, supply, activity, incidents, travel | World and region |

Sort/filter state is local. Selection and commands bind to stable IDs. A row moving after an update cannot change a pending action's target.

## Forecasts

Label forecasts with source time, horizon and assumptions. “Food: approximately 8–12 days at current use” is preferable to a false exact guarantee. Show uncertainty caused by uncommitted shipments, weather, unknown demand or insufficient history. Forecasts must not reveal hidden enemy actions.

## Tutorial presentation

Use concise steps attached to real controls and entities. Never trap the player behind an overlay during danger. Keyboard focus must be recoverable. Skipping or closing guidance leaves the game playable and does not discard pending authoritative commands.

## Accessibility checklist

- All primary flows support keyboard and pointer.
- Controls are remappable and displayed prompts reflect actual bindings.
- UI scaling preserves controls and text without clipping.
- Colour is supplemented by labels, icons and patterns.
- Important audio cues have visible equivalents.
- Motion and repeated flashing can be reduced.
- Alerts can be grouped, prioritised and revisited.
- Text length expansion and non-English glyphs are tested in supported locales.

## Explanation linkage

Every structured blocker links to an entity, definition, codex entry or relevant control. Missing input opens eligible sources; no access opens permissions; low depth opens navigation overlay; belief conflict opens the relevant appraisal without presenting it as an automatic veto.

## Authoring presentation

Show validation errors at the exact definition and field. Distinguish errors that prevent admission from warnings about balance or missing optional presentation. Preview sessions are clearly labelled and separate from the live campaign. Export names the package artifact and dependencies; it does not imply publication.
