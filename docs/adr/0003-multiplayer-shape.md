# 0003 — Multiplayer: separate colonies in shared worlds

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

Noumena supports self-hosted dedicated servers. The shape of multiplayer decides permissions,
ownership, netcode scale and where multiplayer sits on the roadmap.

## Decision

Each player runs their own colony in shared worlds. Co-op on one colony (several players controlling one
faction) is a server setting. Large many-player servers are a later goal the architecture must not rule
out. The first multiplayer release (v0.6) targets 2–8 players. The server is authoritative, each client
receives only what it views, and single-player runs through an in-process local server from v0.0.

## Alternatives considered

- **Co-op in one colony only** — simplest, but conflicting orders and little use of shared worlds.
- **Large MMO-like servers first** — the hardest option; bandwidth and visibility trade-offs would
  dominate early work.

## Consequences

- Factions, ownership and diplomacy are needed (v0.6, v0.8).
- Interest management is required from the first networked version.
- Running modified servers triggers AGPL §13; the handshake advertises the server's source URL.
