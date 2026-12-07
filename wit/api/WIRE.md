# Noumena component ABI 0.1.0

The package is `noumena:api@0.1.0`. The two worlds use the synchronous WebAssembly Component Model canonical ABI for every declared WIT value. Only the byte fields described below have an additional wire layout. All integers in these byte frames are little-endian, unaligned, with no padding. Unknown tags, truncated fields, trailing bytes and impossible counts are errors. Frame magics are four literal ASCII bytes. A blob is a u32 byte length followed by that many uninterpreted bytes. Coordinates are x, y, z as three signed i32s. All bounds describe half-open tile boxes.

## Component and command batches

An `NQ01` record page consists of magic, component definition ID (u32), component schema version (u32), record count (u32), and records. Each record has a nonzero u64 entity followed by a blob in that component's schema. IDs strictly increase. The cursor is exclusive. Zero in the component query’s `after` field starts its first page. A nonterminal page returns the last emitted entity in `next`. The final page returns none. Requested limits range from 1 through 4,096. A due filter includes records with deadlines at or before its tick. Guests check the returned component and schema version before interpreting payloads.

An `NC01` command frame contains magic, command count (u32), then tagged commands in application order. All entity mentions must be nonzero. Components, species, topics, appearances and other definition IDs use the full u32 range, including zero. A spawn never supplies an identity.

| u8 tag | Command | Fields after tag |
|---|---|---|
| 1 | Spawn | component u32, initial payload blob |
| 2 | Despawn | entity u64 |
| 3 | Put or replace component | entity u64, component u32, payload blob |
| 4 | Remove component | entity u64, component u32 |
| 5 | Edit terrain | coordinate, packed tile u32 |
| 6 | Emit event | topic definition u32, payload blob |

A receipt contains reserved entity IDs in spawn order. Subsequent staged calls may use those IDs. All calls in an invocation share one transaction. A packed tile contains a 12-bit material index, 4-bit shape, 2-bit liquid kind, 3-bit depth and 11 flag bits, least significant first. The material definition's u16 payload (`packed_index` in Rust) maps a public registry entry to the 12-bit index. The adapter validates shape, liquid and material availability.

## Species and schema payloads

Schema version 1 of a plant is 40 bytes in this order: species u32, coordinate, biomass u16, age ticks u32, growth remainder u16, last-accounted tick u64, next-update tick u64.

Schema version 1 of an animal is 61 bytes: species u32, coordinate, hunger u32, fatigue u32, age ticks u32, reproduce-after tick u64, activity u8, target u64, last-accounted tick u64, next-update tick u64. Activity 0 is wandering and 2 is resting. Each requires an all-zero unused target. Activity 1 is seeking and requires a nonzero target entity. A generic schema defines its own bounded payload. Ownership, transitions, positions and species references are checked against the host's effective registry and transaction.

Definition lookup returns one optional result per key, in request order. Both key forms address the same global definition registry. A species definition declares its species ID (equal to the enclosing definition ID), component ID, full schema, named rule profile with named signed integer parameters, and appearance definition ID. Parameter names are unique and sorted by UTF-8 bytes. Appearance strings are package asset references. Stable names identify definitions across sessions.

## Read services

Context supplies the world seed and completed tick. World metadata gives extent, optional habitat, and optional active area after activity margins. All three are in tile coordinates. Plan can read these and component/definition data. A phase that can run commands reads its staged data.

Event sequence numbers begin at one per tick. Event reads select the specified retained tick and optional topic and return at most the requested limit after the exclusive sequence cursor, in emission order. Only the previous and current tick are retained. An empty page ends iteration.

Terrain returns one packed tile per requested coordinate in order. Spatial returns one record page per request in order, selected by component, bounds, inclusive squared-distance radius about center, and membership. The edible membership selects plant records with positive biomass. Spatial results are ordered by ascending entity ID. An absent spatial cursor starts the first page and includes the first matching entity. A present cursor is an exclusive lower bound and must be a positive entity ID. A present zero yields an invalid-ID fault. Paths return one outcome per request. A found path returns up to the requested number of steps after the start, in traversal order. Unreachable and per-search budget outcomes are ordinary results. Bounds include the entire admitted search domain. At most 64 paths are requested per call, with at most 2,048 visited nodes and 256 returned steps per path. Random values depend on the host seed, package, system, tick, stream and explicit counter.

Lists of logical service items are bounded by 4,096 unless the path, command or receipt limit applies. Byte lists use their respective byte budgets. The record cap applies to total records returned by one call. A spatial call is refused before any search unless every request limit is positive and the limits of the call sum to at most 4,096. The host checks nested and aggregate byte lengths before copying. A call has a 4 MiB cap, an invocation has 256 calls and 16 MiB of aggregate input/output, and one transaction permits 131,072 cumulative commands. Empty lists and zero-length component/event blobs have their normal WIT representations, subject to the declared schema.

## Lifecycle publications

The scalar status is zero on success. Status 1 through 13 maps in order to malformed data, invalid ID, limit, unavailable, read-only, invalid transition, undeclared footprint, protocol, trap, fuel, memory, watchdog and incompatible. A WIT host-error carries the corresponding enum case and diagnostic UTF-8 text. The numeric scalar codes are one greater than the canonical WIT enum discriminants. Unknown statuses are protocol faults.

Initialize, run-system and migrate-state publish replacement package state once, including empty state. Its bytes are opaque to the host and limited to 1 MiB. A migration may first submit bounded `NC01` put/remove deltas for owned schemas during candidate world loading. Code-only reload cannot transform component data. Plan publishes exactly one `NF01` footprint consisting of magic, count (u32), then that many signed chunk coordinate triples. Triples strictly increase lexicographically in x, y, z order. Empty plans publish a count of zero. The host caps each plan at 4,096 chunks and the unique session footprint at 32,768 chunks per tick.

Present receives only the visible public instance state and input events declared in WIT. Instance state is the appearance contract's public byte payload. Its terminal `ND01` publication has magic, count (u32), then 30-byte draw records in draw order: entity u64, coordinate, appearance definition u32, rgba u32 (`0xRRGGBBAA`), frame u16. Zero draws publish a count of zero.

The first terminal output ends application imports for that phase. Wrong, repeated or missing publication, imports during instantiation or after publication, and failed post-return cleanup fault the invocation and discard staged outputs and changes. A guest cannot convert a latched fault to success by returning zero. The host copies bounded output bytes synchronously inside the import, before post-return. State, commands, allocations and events commit only after successful cleanup.

Enable the SDK's optional `guest` feature to generate bindings. Invoke the public server macro with explicit types, e.g. `noumena_mod_sdk::guest::bindings::server::export_server!(MyRule with_types_in noumena_mod_sdk::guest::bindings::server);`. The client module exposes `export_client!` the same way.

The neighbors service uses the same declared domain, staged terrain and map admission as paths. Each of at most 4,096 requests (36 bytes) returns one 32-bit directed-edge mask, at most 16,384 result bytes per call. Bit `6*h+v` represents horizontal offsets +X, +Y, −X, −Y, stationary XY in that order, and vertical offsets 0, +1, −1, −2, −3, −4 in that order. The stationary tile (bit 24) and bits 30 and 31 are always clear.

A typed SDK batch that cannot be encoded calls `refuse-submit` with its
submission kind, saturating canonical command-frame byte length (u64), and
the encoder's InvalidId or Limit code. The host checks its existing fault,
phase and publication state, charges the attempted call and bytes in normal
submission order, and latches the resulting refusal. The fixed-width notice
cannot stage a command. An unrecognized refusal reason is a protocol fault.

A Rust server rule that returns an application error publishes its stable u32
code and a UTF-8 prefix of its diagnostic through `publish-fault`, then returns
the same scalar status from the export. This is a one-shot terminal output for
an active invocation. Both backends charge one call, four bytes for the code
and the UTF-8 byte length, capped at 1,024. A previous host refusal takes
priority. A caught native panic and a guest trap perform no error publication.
Text is diagnostic only and excluded from saved state and hashes. If an older
guest supplies only a nonzero scalar status, the host still reports the code.

An SDK plan whose typed footprint cannot be encoded calls `refuse-footprint`
with the chunk count. Both footprint imports require an active unpublished plan,
and charge one call before validation. Publication charges the actual frame
length. Refusal charges the canonical attempted length, `8 + 12 * count`, then
latches the count or ordering fault and publishes no footprint.
