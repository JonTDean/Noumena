# Build and play the example mods

**Moss hare** adds a species to the meadow. Its server rule places one hare on a
founder's tile, advances its age every tick and gives it a resting pose every fourth
tick. **Field guide** tints resting animals pale blue using the public slice
received by the client. Either package can run on its own.

From the repository root, use the installed `noumena-mod` tool to create two new
author projects. Each project gets its own Cargo manifest, compiler pin, SDK, WIT
and license texts from the tool. Copy in the sample sources and build them.

```sh
mkdir -p mods
noumena-mod new mods/moss-hare
cp -R content/examples/moss-hare/. mods/moss-hare/
noumena-mod build mods/moss-hare
noumena-mod test mods/moss-hare
noumena-mod package mods/moss-hare --output moss-hare.tar

noumena-mod new mods/field-guide
cp -R content/examples/field-guide/. mods/field-guide/
noumena-mod build mods/field-guide
noumena-mod test mods/field-guide
noumena-mod package mods/field-guide --output field-guide.tar

noumena-client --seed 42 --mod mods/moss-hare --mod mods/field-guide
```

The hare resolves its species by name. The host returns its current numeric ID
and backing animal component. The rule keeps the allocated entity ID in eight
little-endian state bytes. The field guide preserves each matching instance's
ID, position and appearance and selects frame 2 for resting geometry. Draw tint
uses `0xRRGGBBAA`. A package archive contains only its manifest and declared
data, assets and compiled components.

## Refresh an existing project

The CLI embeds a matching SDK and WIT snapshot at project creation. To upgrade,
run the new `noumena-mod new` in a fresh directory, copy its entire `vendor/`
tree into the existing project in place of the old vendor tree, and compare
its compiler pin and Cargo manifest with the author project's versions. Preserve
your mod's source and package manifest. Rebuild and test with the matching host.
Guests built with the additive plan-footprint import need a host that provides
it. Updating the CLI executable alone leaves existing vendor files in place.

## Change the running game

In a development session, change `REST_PERIOD` in the hare source from 4 to 3,
run `noumena-mod build mods/moss-hare` again and press **F5**. On a dedicated
development server started with `--dev-console`, enter `reload`. The next
multiple of three puts the same hare into its resting pose. Save after reloading
to record the new component fingerprint.

To try replacing the native animal system, append
`replaces = ["noumena.base:animals"]` to the hare's `[[systems]]` entry and
start a **fresh world** with that manifest. The hare continues aging and the
base plant system still runs. Save and resume with that package selection.
Adding a replacement that removes an active system recorded in an existing
save requires a new world.

## Bound each invocation

| Resource | Limit |
|---|---:|
| Queried records per call | 4,096 |
| Host transfer per call / per invocation | 4 MiB / 16 MiB |
| Host calls per invocation, including final publication | 256 |
| Total commands across a transaction | 131,072 |
| Chunks per plan / unique chunks per session tick | 4,096 / 32,768 |
| Opaque state per package | 1 MiB |
| Guest linear memory / instruction fuel per invocation | 64 MiB / 1,073,741,824 |

A terrain plan returns strictly increasing unique chunk coordinates. The hare's
plan is empty because its rule only reads and writes component records. For large
queries, use the last entity ID as the exclusive cursor for the next page. State, staged writes and allocations
commit together. Invalid output, fuel exhaustion or a trap discards the
transaction and disables the system. The server diagnostic records the
package, system, tick and code. A watchdog interruption pauses simulation.

## Migrate saved state

During code-only reload the host calls the changed guest's `migrate` with equal
schema versions. The hare validates its eight-byte state and returns it. For a
new saved-state format, increase both the package's SemVer and the positive
`state_schema` in its manifest. Implement each supported transition in
`Rule::migrate`. Decode and validate the old bytes, return the new opaque state,
and return an error for an unsupported version pair. When migrating owned
component data during save loading, submit bounded `Put` or `Remove` commands
through `MigrationHost`. Code-only reload permits opaque state changes only.
The server validates the entire candidate before switching the running world.

The public framing, service bounds and diagnostic codes are specified in the
[wire contract](../wit/api/WIRE.md).
