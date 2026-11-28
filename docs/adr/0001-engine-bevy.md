# 0001 — Build on Bevy

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

Noumena needs an ECS-based Rust engine able to drive about 1,000 pawns, 10,000 animals and tens of
thousands of plants, with a headless mode for dedicated servers.

## Decision

Use Bevy, pinned to 0.20.x. Upgrade deliberately, once per Bevy release, as a roadmap task. Renovate
groups Bevy crates and holds them for approval.

## Alternatives considered

- **Amethyst** — the first engine considered. It was archived in 2022; Bevy is its effective successor.
- **A custom engine** — full control, but years of work that wouldn't advance any pillar.

## Consequences

- Bevy's breaking changes land on Noumena once per release; pinning makes that a planned task.
- Bevy's ECS scheduler gives parallel system execution and ambiguity detection for determinism.
- Bevy 0.20 requires rustc 1.95 or later, so the toolchain is pinned at 1.100.1.
