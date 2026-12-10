# v0.15 validation and expectations

All tests and budgets below are future requirements. Documentation checks do not establish these outcomes.

## Acceptance registry

| ID | Scenario | Observable requirements |
|---|---|---|
| N15-PROGRESSION | Trace all required research and production paths | No unreachable mandatory input or unseeded cycle; real unlocks and costs |
| N15-AMBITIONS | Complete one milestone in every track | Correct evidence, one receipt, no duplicate reward on replay |
| N15-CAMPAIGN | Complete a chosen ambition and continue | Ordinary gameplay only; campaign remains playable |
| N15-STARTS | Run all four presets over representative seeds | Valid actors/resources/access, disclosed constraints, recovery route |
| N15-TUTORIAL | Complete, skip, resume and review lessons | Real actions observed; no hidden grants or repeated commands |
| N15-DASHBOARDS | Diagnose stock, power, route and health failures | Correct explanation, scoped query, actionable control |
| N15-FORECAST | Compare forecast with known scenarios | Assumptions displayed; stale/insufficient data explicit |
| N15-SOCIETY-UI | Inspect contrasting pawn reactions | Witness-scoped facts, motives and player authority remain clear |
| N15-ACCESSIBILITY | Keyboard/pointer, scales, palettes and locales | Core flows usable without colour/audio alone or clipped controls |
| N15-SETTINGS | Change aging and threat settings mid-save | Future-only effects, saved tick, co-op permissions |
| N15-AUTHORING | Export two sample packages and reload elsewhere | Normal admission, no private editor state, public mod surfaces |
| N15-COMPAT | Migrate supported saves and mods | Preserved semantic state, original bytes retained, clear rejection |
| N15-SOAK | Long campaign with history and population growth | Bounded caches/backlogs, durable obligations retained |
| N15-MULTIPLAYER | Eight clients with separate colonies and co-op | Permissions, reconnects, idempotence and hidden-information boundaries |
| N15-SCALE | Whole-game useful-work workload | Budgets and active progress both pass |
| N15-HANDOFF | Audit release evidence bundle | Exact commits/packages/artifacts, unresolved blockers explicit |

## Campaign walkthrough evidence

Record one Lone Founder campaign and one Colony Charter campaign. Both establish shelter and food, encounter a recoverable setback, develop a relationship or institution, research and build useful infrastructure, travel or trade, and progress toward an ambition. At least one continues after completing an ambition.

Use normal controls; scenario creation may declare finite starting stock. No developer spawning, direct model calls or disabled subsystems can stand in for ordinary acquisition and consequences. Record actions and snapshots so another reviewer can reproduce the route.

## Quantitative ambition checks

Continuous objectives count simulation ticks and sample their explicit predicates at defined intervals. Test boundary ticks, temporary failures, save/load, focus change and setting changes. Completing at exactly the threshold emits one receipt; crossing it again after replay does not emit another.

Present-state milestones and historical event milestones use different evidence rules. Importing a save with 100 residents may meet a population condition but cannot invent a year of continuous prosperity.

## Content validation

Verify the actual catalog contains at least 100 functional recipes and 40 meaningful research projects. Check definition references, acquisition paths, stations, uses, localisation and presentation coverage. Report every excluded filler/unreachable entry rather than silently counting it.

Run authored scenario validation against multiple fixed seeds per preset, plus edge seeds with scarce resources, harsh climate and obstructed terrain. A validation failure names the missing dependency and responsible content row.

## Performance gates

Use the shared integrated workload, including real production, transit, circuits, water, clinical work, abilities, social decisions and background worlds. Target 180 TPS normal reference operation, 60 TPS combat stress, eight-client 120 TPS with the existing bandwidth target, and 60 FPS at the default view. Cold startup ≤5 seconds; full save load ≤10 seconds cold and ≤3 seconds warm.

Measure minimum-spec performance on actual qualified hardware, not by labelling a reference-machine run “minimum spec.” Retain existing memory ceilings until explicitly revised. Sample frame pacing, query latency, input acknowledgement, oldest queued work and backlog growth; throughput alone is not sufficient.

## Long-duration qualification

Run a 100,000-tick deterministic soak for routine regression and a separate extended release soak covering at least a full calendar year in the representative campaign. The extended run is a milestone qualification job, not a requirement to run on every small documentation change. Preserve exact run duration and simulated days in evidence.

## Adversarial cases

Duplicate milestone facts; replaced definition revision; destroyed tutorial target; unauthorized settings change; stale sorted row; missing package on load; interrupted autosave; creator exports invalid reward source; forecast receives hidden foreign state; user changes aging rate around adulthood; reconnect after a reward commit. Each has an explicit refusal or idempotent recovery expectation.

## v1.0 readiness evidence

A signed-off evidence index must identify remaining gameplay blockers, known limitations, qualified platforms, API/save/protocol compatibility, content/package hashes, localisation coverage, accessibility review and release-artifact provenance. Legal review and publication remain existing v1.0 obligations, not claims established by v0.15 tests.
