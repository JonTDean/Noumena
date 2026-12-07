# Noumena roadmap

Noumena is built in milestones. Each minor version before 1.0 is one milestone, and each has an
expectation doc in [`versions/`](versions) that says what it must deliver, how that is proven, and
what has to be true before it can be tagged. The [foundation design](design/2026-11-28-foundation-design.md)
explains why the roadmap is shaped this way.

## Pillars

Every version advances at least one of the reasons Noumena exists:

1. **Scale** — about 1,000 pawns working, 10,000 animals, tens of thousands of plants and hundreds of
   events at once, with emergent outcomes from those systems interacting.
2. **Fast loading** — startup and save loads in seconds, tracked as numbers in CI.
3. **Modding** — a dedicated, easy API that reaches every system, the UI and pawns; mods may be sold.
4. **One world, plus more worlds** — the whole world is one map with height levels; further worlds
   are generated from words the player finds, and every world keeps living.
5. **Multiplayer** — self-hosted dedicated servers; each player runs a colony in shared worlds.

## Versions

| Version | Theme | Pillars | Status |
|---|---|---|---|
| [v0.0](versions/v0.0.md) | Foundation: repo, build flow, CI, releases, tests, licensing | all | released 2026-11-29 (`v0.0.1`) |
| [v0.1](versions/v0.1.md) | World and simulation core: chunked world with height levels, saves | 1, 2, 4 | implemented locally; release gates pending |
| [v0.2](versions/v0.2.md) | Life at scale: plants, animals, pathfinding, detail tiers | 1 | implemented locally, measured |
| [v0.3](versions/v0.3.md) | Mod API foundations: data packages, WASM host, SDK and tools | 3 | qualified locally |
| [v0.4](versions/v0.4.md) | Pawns and work, built through the mod API | 1, 3 | planned |
| [v0.5](versions/v0.5.md) | Events and emergence; moddable UI | 1, 3 | planned |
| [v0.6](versions/v0.6.md) | Multiplayer: dedicated servers, colonies, co-op | 5 | planned |
| [v0.7](versions/v0.7.md) | Many worlds: the gate, word-generated worlds, background simulation | 4, 1 | planned |
| [v0.8](versions/v0.8.md) | Factions and conflict | 1, 5 | planned |
| [v0.9](versions/v0.9.md) | Stabilisation: API 1.0 candidate, save compatibility, polish | all | planned |
| [v1.0](versions/v1.0.md) | Release | all | planned |

Deferred, milestone unassigned: [connected-body water levelling](adr/0010-water-levelling.md),
including flat-ground staircases and symmetric small-puddle stalling.

After 1.0: large many-player servers, scripting-language mods running on WASM, and more.

## Why this order

- **The mod API (v0.3) comes before pawns (v0.4)** so that pawns, their looks, animations and work are
  built through the same public API mods use. That is the only reliable way to make sure mods can reach
  everything.
- **The world, saves and scale (v0.1–v0.2) come first** because every later system sits on chunked
  world storage, deterministic ticks and the performance harness.
- **Multiplayer (v0.6) follows the core loop** but the client already runs through an in-process local
  server from v0.0, so the client–server split is exercised long before real networking.
- **Many worlds (v0.7) builds on multiplayer** so the background simulation tier is designed for servers
  that host several worlds at once.

## How the docs work

- Near versions are fully detailed. Distant versions have every section with provisional numbers, and
  are refined when their milestone starts.
- Scope changes go through a pull request to the version's doc.
- `moon run root:docs-check` checks every doc has the [template](versions/TEMPLATE.md)'s sections.
- The release gate (`noumena-release gate`) refuses a tag unless its version doc exists, and refuses a
  non-pre-release tag until the doc's exit checklist is fully ticked.
- [`versioning.md`](versioning.md) defines the game, mod API, save-format and protocol versions.
- [`adr/`](adr) records each architecture decision and the alternatives that were turned down.

## Development infrastructure

Foundation task labels Ver. 0.9–0.14 and the
[Ver. 0.15 infrastructure backlog](design/plans/ver-0.15-backlog.md) identify
development work packages, not new game versions. Their
[execution plan](design/plans/2026-12-04-local-workflow.md) preserves the game
milestones above. Gameplay deferrals remain on this roadmap.
