# v0.11 proposed interfaces

These are behavioural interface contracts, not declarations of existing Rust symbols.
Existing public SDK types must be inspected before choosing additive names and wire tags.
[Shared contracts](../expansion/contracts.md) govern bounds and compatibility.

| Interface family | Inputs | Outputs | Required invariant |
|---|---|---|---|
| Entity lookup | Stable ID, viewer/session | Authorised typed projection, revision | No roster-index identity |
| Command admission | Session, request ID, actor, intent, expected revisions | Committed receipt or reason | No unauthenticated fallback |
| Resource transfer | Source lot, quantity, destination, revisions | Reservation and eventual receipt | One custody location |
| Recipe work | Recipe definition, station, desired count | Order and resource demand | Costs from admitted definitions |
| Fact publication | Kind, participants, witnesses, payload | Unique fact ID | Exactly-once consumer application |
| World transfer | Source/destination, people and lots | Manifest and recovery state | Identity and ownership survive |
| Calendar query | Current server tick, saved epoch | Date and biological age | Hardware-independent time |
| Legacy write adapter | Old schema tag and encoded mutation | Canonical transaction or explicit reason | No second authority |

## Record semantics

Canonical references include an entity identifier and owning world/colony where needed for lookup.
Definition references are namespaced and resolved through admitted packages, not hard-coded enum growth.
Item lots distinguish owner from holder: a caravan can carry a trader's goods without acquiring them.
Requests contain intent, not client-computed trusted inventory deltas.
Facts identify committed changes; predictions remain client-only and cannot become authoritative facts.

## Legacy mapping

Old inventory slots map to their existing definitions. Updating one old slot must not erase newer
item definitions omitted from the old layout. Compare the legacy writable projection against its
previous version, validate the delta, and apply through canonical transactions.
Legacy health and positional fields map only where representable. Reject an unrepresentable operation
with a documented reason; do not silently truncate rich state or claim all new features fit old codecs.
Simultaneous legacy and new writes follow deterministic server sequence and revision checks.

## Queries

Filters include colony, world, domain, and stable continuation key. Results expose snapshot revision
and bounded next-page tokens. If a pinned snapshot expires, return expiration explicitly.
Target details include location, current activity, unmet prerequisites, and related object links.
Reason codes carry typed parameters; localisation occurs in the client.

## Extension examples

A mod adds a new ore and harvest yield without extending a fixed seven-slot inventory.
A mod supplies a recipe and station capability through definitions, then uses ordinary QueueRecipe.
A mod listens for a committed aid fact and supplies a new appraisal without duplicating treatment.
A legacy mod edits a represented priority through its adapter and sees the updated canonical priority.
