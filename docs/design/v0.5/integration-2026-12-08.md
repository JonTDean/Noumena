# Active worktree integration — 2026-12-08

This note supersedes the planning packet's older assumptions about a pristine v0.4-only base.
The owner explicitly requested local integration into `.worktrees/noumena-v04-pawns` while another
agent continues the original v0.7–v0.9 work. The integration changes documentation only.

## Observed state

- Current branch at integration: `feat/v0.7-many-worlds`, HEAD `736a0662ba1126a7adc071a278219b3269554426`.
- v0.4 pawn implementation is committed at `972a851`; Events through `a064463`; Multiplayer through
  `736a066`. Their version documents report local qualification, not hosted merge/release.
- Uncommitted Many Worlds work includes ecology module moves, realm APIs, client/server/save/network
  changes and `worlds-background` benchmark changes. Those edits and staged renames belong to the
  active implementation agent and are preserved.
- Inspected workspace package still declares 0.3.0, while the in-progress save constant is 6 and
  protocol constant 2. These facts are a snapshot, not a consistent release manifest. Never select
  a save/API/protocol number by interpreting the renamed roadmap alone.

## Numbering and evidence

| Existing implementation label | New roadmap target |
|---|---|
| v0.4 Pawns | v0.4 Pawns |
| New Living Settlements | v0.5 |
| v0.5 Events | v0.6 Events |
| v0.6 Multiplayer | v0.7 Multiplayer |
| v0.7 Many Worlds | v0.8 Many Worlds |
| v0.8 Factions | v0.9 Factions |
| v0.9 Stabilisation | v0.10 Stabilisation |

Do not rename active branches, rewrite commits/tags, renumber save formats or reinterpret benchmark
artifacts as part of this documentation integration. Reconcile executable game versions, scenario
selectors, budget keys, compatibility fixtures and release tooling together in the integration lane.
Events/Multiplayer qualification links retain their original filenames and measurements.

`docs/perf/budgets.toml` was already modified by the active agent and remains untouched. The new gate
is staged as [budgets.proposed.toml](budgets.proposed.toml). Apply it only when the scenario exists and
the old `version = "0.5"` Events gate has a deliberate compatibility/renumbering transition. There must
be no ambiguity between old runnable Events fixtures and newly planned Living Settlements scenarios.

## Required adjustments to execution

1. T00 freezes a coherent integration base that INCLUDES the completed later-system commits the owner
   wants retained. Do not reset this branch to old v0.4. Obtain v0.4 fixtures from history in addition
   to fixtures for the actual Events/Multiplayer/Many Worlds integration base.
2. T01 inventories current SDK schema, directory layout and admitted package versions. Replace the
   stale expected API 0.2→0.3 assumption with an increment from the actual current API. Record the
   old→new manifest; leave independently versioned protocol/save numbers based on real compatibility.
3. T03 uses existing server/session/colony permissions. T27/T28 test the new state with the existing
   Events and Multiplayer paths; add save/rejoin/replication coverage for household, goods and social
   state instead of treating networking as absent.
4. Preserve the active agent's realm/background APIs. Define deterministic background behavior for new
   systems against that actual implementation before claiming integrated Many Worlds acceptance.
   The dated spec's deferred background work means v0.5 must not independently invent a second realm
   subsystem; it does not authorize freezing existing worlds or dropping their state.
5. T29 verifies the new workload with existing later subsystems present, documents their enabled state,
   and runs the preexisting event/network/world scenarios as regressions after version reconciliation.
6. Gameplay implementation remains with the assigned agents. This change does not claim that the
   Living Settlements features are implemented or that the existing code has been independently
   requalified today. T00 is pending until the active handoff and source-specific checks are recorded.

## Provenance and preservation

Source planning packet: stash `0df3071e947806726ef375c385fda368e73e3c4d` from the original checkout.
Only the five planning documents and Living Settlements milestone content were imported; current
version/roadmap docs were reconciled in place. The old README, art, launcher, Moon configuration and
other stash changes were not applied. The stash remains available in full.
