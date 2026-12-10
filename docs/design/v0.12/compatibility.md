# v0.12 compatibility and network expectations

## Terrain and generation

Existing generated chunks retain their terrain and deposits. New biome definitions apply to newly
generated regions according to saved generator version; do not regenerate occupied areas on load.
Where an old save lacks a new field, migration assigns a documented neutral or provenance-derived value.
Do not infer hidden valuable ores, crops, furniture, or reservoirs from decorative tiles.

## Liquid migration

Preserve existing integer water volumes exactly. Build the new connectivity representation from saved
terrain. Initialise deterministic solver metadata once, record the migration version, and account for
all terrain-to-utility conversions. No levelling occurs invisibly during decoding.
The first normal simulation ticks may visibly settle previously accepted staircases; document this
behaviour and provide a pre-upgrade save copy. Existing water is not removed to avoid a difficult flood.

## Save checkpoints

Capture weather state, snow storage, basin frontier, topology revision, remainder state, transfer queue,
pipe/tank contents, contamination, soil moisture, growth fractions, product cooldowns, wound progression,
care reservations, and building condition. Derived displays can be rebuilt from these records.

## Multiplayer

Only authorised builders alter barriers or utility devices. Co-op permissions can delegate water
management without granting control of every household's possessions.
A stale gate/sluice command cannot apply against a newly rebuilt topology without revalidation.
Clients interpolate presentation but never predict authoritative flood damage or clinical death.
Reconnect restores current warnings and device states without reapplying a previous construction job.

## Background worlds

Weather, food decay, plant growth, herd needs, and clinical obligations advance from the same clock.
Floods and consequential disease events promote affected regions to sufficient detail.
Repeated focus changes cannot improve harvests, reset infection timers, or freeze a failing dam.

## Mod compatibility

Species, crops, treatments, buildings, and devices have versioned definitions.
Missing required definitions fail with references to affected entities; optional cosmetic assets may
use declared placeholders. A removed crop definition cannot silently become a more valuable crop.
Water solver replacement must preserve source/sink and topology APIs, not bypass conservation.
