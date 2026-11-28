# 0006 — The simulation depends only on non-rendering Bevy crates

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

The same simulation must run in a headless dedicated server and inside the client. Determinism matters
for replays, bug reports and tests.

## Decision

- `noumena_core` and `noumena_sim` depend only on `bevy_ecs`, `bevy_app` and `bevy_time`, never on
  rendering or windowing crates. `moon run root:boundary` enforces this for them and `noumena_server`.
- The dedicated server is the simulation built headless; the client adds rendering and UI, and runs
  single-player through an in-process local server on its own thread.
- The simulation runs on a fixed tick, separate from the frame rate. The same binary, seed and inputs
  give the same state hash: randomness comes from seeded per-label streams, iteration order is always
  sorted by a stable id, and simulation schedules use Bevy's ambiguity detection at error level.

## Alternatives considered

- **A custom ECS separate from Bevy** — it would duplicate Bevy's scheduler and need a sync layer.
- **Simulation inside the client app** — a dedicated server would then mean a rewrite.

## Consequences

- Bit-for-bit determinism across platforms isn't required (the server is authoritative), but nothing
  may rule it out.
- The client–server split is exercised from v0.0, long before real networking in v0.6.
