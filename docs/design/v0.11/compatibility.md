# v0.11 persistence and multiplayer

## Scope

Preserve supported v0.10 data and mod contracts through explicit adapters and migrations.
No game/API/save/protocol constants are changed by this documentation task.

## Migration precedence

1. Read schema and provenance before interpreting any record.
2. Canonicalise verified identity links; never join on name alone.
3. Treat known summaries as derived mirrors rather than additional resources.
4. Materialise known count-only stores only where their schema establishes independent ownership.
5. Preserve unknown history as unknown; do not invent friendships, birthdays, or achievements.
6. Keep unmatched combat records as transient legacy actors where their role is known.
7. Stop an ambiguous conversion with a report and retain source bytes rather than dropping data.

Age migration repairs the known built-in days/years error using schema provenance. It must not
reinterpret every mod's value 18 as years. Preserve explicit life stage and report inferred age
baselines when no birth information exists. Migrations are idempotent and never apply twice.

## Save contents

Persist canonical entities, lots, jobs, reservations, calendar epochs, biological fractions,
session watermarks, recent outcomes, social fact cursors, travel manifests, and topology revisions.
Caches may be rebuilt only when their rebuild cannot change authoritative ordering or custody.
Use the existing extensible save container for versioned component records where possible.
If a future container change is necessary, it needs its own migration and header tests.

## Multiplayer

Session ownership is assigned by the server. An unknown session is not unrestricted.
Co-op permissions are explicit; a shared colony is not universal access to every colony.
Rejected foreign mutations leave state unchanged. Read permissions also apply to query pagination.
Disconnect does not cancel a committed shipment or grant a second reservation after reconnect.
A repeat request receives its previous outcome; an expired request cannot execute again.

## Legacy mods

Preserve ABI layouts and phase ordering. Adapters translate represented writes to canonical state.
Document unsupported representations explicitly rather than accepting a write and ignoring it.
Read compatibility without write compatibility is not sufficient for the promised mod contract.

## Required upgrade fixtures

- Old pawn inventory plus carried-stack summary.
- Unfinished blueprint with delivered materials.
- Existing settlement resident and similarly named unrelated pawn.
- Raid in progress with synthetic legacy defenders.
- Count-only background stocks with proven ownership.
- Household with a deceased referenced member.
- Pending command and travel manifest around save boundaries.

Compare preserved semantic identity/resources and deterministic continuation after migration.
Do not promise equal old/new state hashes when representations and rules intentionally change.
