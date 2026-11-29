use std::collections::BTreeSet;

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen};

use super::seed::Soil;
use super::state::deadline;
use super::{EcologyConfig, EcologyState, Plant};

impl Plant {
    fn account(&mut self, t: u64, config: &EcologyConfig) {
        let elapsed = t - self.last_accounted;
        self.age_ticks = self
            .age_ticks
            .saturating_add(u32::try_from(elapsed).unwrap_or(u32::MAX));
        let cost = u64::from(config.growth_ticks.get());
        let credit = elapsed.saturating_add(u64::from(self.growth_remainder));
        let biomass = u64::from(self.biomass).saturating_add(credit / cost);
        let cap = config.mature_biomass.get();
        self.biomass = biomass.min(cap.into()) as u16;
        self.growth_remainder = if self.biomass == cap {
            0
        } else {
            (credit % cost) as u16
        };
        self.last_accounted = t;
    }
}

impl EcologyState {
    /// Read-only input footprint of plant work due through the upcoming completed tick.
    pub fn plant_required_chunks(&self, t: u64) -> BTreeSet<ChunkCoord> {
        self.batches
            .keys()
            .take_while(|(due, _)| *due <= t)
            .map(|(_, c)| *c)
            .collect()
    }
}

pub(super) fn update_plants(
    tick: Res<SimTick>,
    generator: Res<WorldGen>,
    registry: Res<MaterialRegistry>,
    config: Res<EcologyConfig>,
    mut state: ResMut<EcologyState>,
    mut store: ResMut<ChunkStore>,
) {
    let t = tick.get() + 1;
    let mut due = Vec::new();
    // Detach all due work before any requeue, including on the final executable tick.
    while state
        .batches
        .first_key_value()
        .is_some_and(|((when, _), _)| *when <= t)
    {
        due.push(state.batches.pop_first().expect("observed a due batch"));
    }
    if due.is_empty() {
        return;
    }
    let soil = Soil::new(&registry);
    for ((_, chunk), mut ids) in due {
        ids.sort_unstable();
        let next = deadline(chunk.origin(), generator.seed, &config, t);
        for id in ids {
            let mut plant = state.plants[&id];
            plant.account(t, &config);
            if plant.age_ticks >= config.lifespan.get()
                || !soil.supports(store.tile(&generator, plant.position))
            {
                state.plants.remove(&id);
                state.edible.remove(id);
                continue;
            }
            if state.plants[&id].biomass == 0 && plant.biomass > 0 {
                state.edible.insert(id, plant.position);
            }
            plant.next_update = next;
            state.plants.insert(id, plant);
            state.batches.entry((next, chunk)).or_default().push(id);
        }
    }
}
