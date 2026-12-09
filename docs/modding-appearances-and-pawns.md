# Modding appearances, pawns, and work (Mod API 0.2)

Noumena v0.4 bumps the public Mod API from `0.1` to `0.2` (packages declaring `api = { major = 0, minor = 1 }` continue to load unchanged). All pawn state, dual-mode controls, job reservations, construction, mining, hauling, and stockpiles run through the public `noumena_mod_sdk` surface so mods can extend or replace any piece without engine changes.

## 1. Appearance formats

An appearance asset declared under `assets = [...]` and bound via `kind = "appearance"` accepts one of three validated TOML forms:

### Vector quads (`0.1` compatible)

```toml
[[quad]]
bounds = [0.18, 0.58, 0.82, 0.84]
rgba = [37, 64, 27, 255]
```

### Procedural pixel character rig (`0.2`)

Uses the shared 60-part procedural rig, 18 fantasy race presets, 696 anatomy/wardrobe/head variants, 14 animated actions, 7-color palette, and 6 skin surface modes (`0` plain, `1` scales, `2` fur, `3` stone, `4` fire, `5` water).

```toml
[character]
race = "dragonfolk"
sex = "female"
colors = ["#9d7951", "#58685b", "#71553c", "#d5bb82", "#b89645", "#f5be52", "#463a2b"]

[character.variants]
head = "reptilian"
horns = "crown-spikes"
wings = "dragon"

[character.outfit]
chest = "plate-armor"
upper_back = "rune-cloak"
```

### Layered sprite sheets & animations (`0.2`)

For custom painted or pixel sprite sheets, declare each texture PNG in `package.toml` `assets` and reference it from `[[layer]]` + `[animations.<state>]`:

```toml
[[layer]]
id = "body"
texture = "assets/body.png"
cell_size = 128
pivot = [64, 112]
tint = [255, 255, 255, 255]

[[layer]]
id = "clothing"
texture = "assets/clothing.png"
cell_size = 128
pivot = [64, 112]
tint = [127, 166, 116, 255]

[animations.idle]
duration_ms = 400
loop = true

[animations.idle.directions]
south = [[0, 0, 128, 128], [128, 0, 128, 128]]
east = [[0, 256, 128, 128], [128, 256, 128, 128]]
north = [[0, 512, 128, 128], [128, 512, 128, 128]]
west = [[0, 768, 128, 128], [128, 768, 128, 128]]
```

Animation playback is strictly presentation-only and never affects authoritative simulation hashes or save state.

## 2. Pawn & job systems (`Phase::Pawns`)

Tick execution order in Mod API `0.2` is:

`plants` -> `animals` -> `pawns` -> `liquids` -> `lifecycle`

The base package registers two systems in `phase = "pawns"`:
- `noumena.base:pawns`: consumes `noumena.base:player_command` events (`PawnCommand` wire format `NP01` from `noumena_mod_sdk::schema::pawns`), ticks pawn needs/moods/relationships, and resolves direct Avatar Mode and tactical Colony Mode orders.
- `noumena.base:jobs` (`after = ["noumena.base:pawns"]`): sweeps expired reservation leases, batches idle pawn assignment by work priority, and executes mining, multi-storey construction, hauling, foraging, crafting, and custom mod jobs.

## 3. Replacing appearances, adding jobs, or overriding base rules

A mod package depending on `noumena.base` can:
1. Override any appearance definition using `replaces = "noumena.base:colonist_appearance"`.
2. Dispatch or handle `PawnCommand::CustomJob { entity, job_kind, target }` and `noumena.base:hero_ability` events.
3. Schedule a new system in `phase = "pawns"` (`after = ["noumena.base:jobs"]`) or replace base logic outright with `replaces = ["noumena.base:jobs"]`.
