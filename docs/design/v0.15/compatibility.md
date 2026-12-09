# v0.15 compatibility, persistence and multiplayer

## Persistent campaign data

Save scenario provenance, active rules, effective setting changes, research state, ambition definitions/revisions, milestone receipts, observation watermarks, tutorial progress where appropriate, discovery knowledge and authoring package dependencies. Local dashboard layout and accessibility preferences remain client preferences unless explicitly shared.

Do not persist a forecast as authoritative truth. Recompute it from current records and mark it stale until ready. Do persist milestone evidence needed to prevent duplicate rewards and explain completed history.

## Old campaigns

Import supported v0.10 and intermediate saves through the established migration chain. New ambitions are available but do not award a full campaign history based on guessed past actions. Existing concrete state may satisfy a milestone explicitly defined as a present-state condition; duration or event-based milestones begin observation at adoption unless reliable historical evidence exists.

New tutorials offer context-appropriate lessons without forcing an established colony through destructive beginner steps. A player with a furnace need not demolish and rebuild it to learn the UI.

## Definition changes

A changed ambition or tutorial definition has a new revision and an explicit migration policy. Preserve completed historical receipts under their original revision. Map equivalent unfinished milestones where the authored migration says so; otherwise present the changed goal without reclaiming spent resources or silently awarding a new reward.

A missing required package blocks admission with a report. Optional presentation assets may use documented fallbacks, but missing gameplay rules cannot be substituted with invisible defaults.

## Multiplayer

Each player sees tutorials and local presentation preferences appropriate to their session. Colony ambitions are colony-owned; tracking preferences may be local. A co-op role with management permission can select a colony ambition, while a visitor cannot change goals or world settings.

Only authorised server roles change world policies. All affected clients receive the effective tick and new values. Reconnecting clients obtain current progress and acknowledged commands; they do not award milestones locally.

## Long-running history

Keep durable identity, family, ownership, treaties, active obligations and completion receipts. Bound transient event caches and query snapshots. Archiving descriptive history must retain summaries and references sufficient to explain current consequences. Never use history pruning to erase a debt, disease or unresolved incident.

## Recovery expectations

Original save bytes remain available until migration and write complete. A failed load names the problematic package, schema or record and leaves the current valid campaign untouched. Recovery actions are explicit: restore package, select backup, or run an available documented migration. “Continue anyway” cannot mean silently discarding authoritative state.

## Authoring compatibility

Exported packages declare their required capabilities and schemas. Preview and release package hashes are distinguishable. A scenario uses normal admission on another machine and cannot depend on private editor state. Existing mod compatibility guarantees still apply; v0.15 authoring tools do not create an exception.

## Qualification fixtures

An established v0.10-derived colony; a mid-v0.13 family with accelerated aging; a v0.14 train in transit; partially completed ambition duration; completed reward receipt; skipped tutorial; modded research graph; disconnected co-op player; full event history near archival threshold; interrupted save write. Each fixture names expected semantic invariants and continuation evidence.
