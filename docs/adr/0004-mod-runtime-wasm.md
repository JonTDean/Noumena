# 0004 — Mods are data packages plus sandboxed WebAssembly

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

Modding must reach every system, the UI and pawns, be easy to use, work safely on multiplayer servers,
and let authors sell their mods. The simulation runs at a scale where per-entity calls are expensive.

## Decision

Third-party mods are **data packages** (content: definitions and assets) plus **WebAssembly modules**
(behaviour) run by Wasmtime against a WIT interface, with a Rust SDK first. The client, server and
performance-critical services (ECS, world storage, pathfinding, spatial queries, networking, rendering)
stay native Rust. Rules that shape the API:

- Bevy types never appear in the public interface; WIT is the contract, with its own version.
- Mods receive batches of component data and events and return batches of validated commands.
- Pathfinding and spatial queries are native host services.
- Mods get persistent state, explicit scheduling dependencies and save migrations.
- Server-authoritative behaviour and client presentation are separate surfaces.
- The sandbox and determinism are configured explicitly, not assumed.
- The base game's content and rules go through the public API; the v0.3 spike decides whether base
  rules run as WASM or as native code built against the same SDK.
- Ease of use is a deliverable: template, `noumena-mod` tool, hot reload and documentation.

## Alternatives considered

- **Data packages + Lua** — easiest for modders, but slower, with garbage-collection pauses at this
  scale, and mods ship as readable source, which makes selling them harder.
- **Native plugins** — full speed, but surviving updates needs a deliberately versioned C ABI, and with
  no sandbox a server can't safely push them to players.
- **Separate processes over a protocol** — no ABI concerns, but IPC overhead and OS sandboxing make it
  suitable only for trusted tools.

## Consequences

- More engine work up front (host, WIT, sandbox), all before pawns are built (v0.3 before v0.4).
- Mods can be distributed by servers and sold as compiled modules.
- Other scripting languages can be offered later as WASM mods.
