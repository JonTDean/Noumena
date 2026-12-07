# 0013 — Network transport and interest-managed replication

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

v0.6 turns Noumena's in-process local server into a real multi-client dedicated server (2–8
players, separate colonies or co-op, `PROTOCOL_VERSION = 1`). The roadmap called for a spike
evaluating `bevy_replicon`, `lightyear`, or a dedicated transport crate (`crates/noumena_net`)
against Noumena's constraints:

- `#![forbid(unsafe_code)]` across the entire workspace.
- Offline-locked builds with minimal trusted dependencies.
- Interest management over 10,000+ terrain slices, ecology records, pawns, and active events
  with steady-state bandwidth `<= 256 kbit/s` per client.
- Identical protocol semantics between single-player local channels and networked clients.

## Decision

Implement `crates/noumena_net` directly on `std::net::{TcpListener, TcpStream}` using
length-prefixed `postcard` frames with adaptive `zstd` compression over Noumena's existing
interest-managed `ClientMessage` / `ServerMessage` protocol.

## Alternatives considered

- **`bevy_replicon`** — designed around ECS entity/component replication, which duplicates
  Noumena's packed chunk slices, `EcologyPage` pagination, and opaque mod component snapshots
  while introducing extra Bevy-version coupling.
- **`lightyear`** — targets fast-paced client prediction / rollback shooters over UDP; adds
  substantial dependency surface and unsafe transport internals unnecessary for a deterministic
  colony-sim server with authoritative tick streaming.

## Consequences

- `crates/noumena_net` has zero new third-party dependencies, stays `#![forbid(unsafe_code)]`,
  and reuses `postcard`, `zstd`, and `xxhash-rust` already in the workspace.
- Every client maintains an independent interest-managed `Stream` (`ViewRegion`, `Frontier`,
  `SliceDelta`, filtered `ColonySnapshot` and `EventsSnapshot`).
- Protocol version checks, AGPL §13 `source_url` advertisement, reconnect tokens, and
  hash-verified server-to-client mod bundles live cleanly in `noumena_net::handshake`.
