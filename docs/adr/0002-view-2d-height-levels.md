# 0002 — 2D top-down view with height levels from day one

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

The view decides the art pipeline, the renderer, how modders make looks and animations, and how much
10,000 animals cost to draw. The whole world is one map.

## Decision

A 2D top-down view with height levels (underground, surface and sky), designed in from the start: each
world is a 3D grid of chunks, and the player views one level at a time with the levels below faded.

## Alternatives considered

- **2D top-down, one layer** — cheapest to draw and easiest art for modders, but no digging down or
  building up, and adding levels later would mean reworking storage, pathfinding and rendering.
- **3D or isometric** — the most visual flair, but much harder for modders (models and rigs) and costly
  to render at this entity count.

## Consequences

- Pathfinding must work across levels (two scales: regions within a level, plus links between levels).
- The world holds several times as many tiles; chunking and detail tiers keep that affordable.
- Art stays 2D sprites, which keeps modding looks and animations easy.
