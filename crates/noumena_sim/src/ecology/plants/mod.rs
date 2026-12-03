mod edit;
mod spread;
use std::collections::BTreeSet;

use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen};

use super::seed::Soil;
use super::state::deadline;
use super::{EcologyConfig, EcologyState, LifeId, Plant};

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
    pub fn plant_required_chunks(&self, t: u64, config: &EcologyConfig) -> BTreeSet<ChunkCoord> {
        let mut chunks = BTreeSet::new();
        let Some(habitat) = self.habitat() else {
            return chunks;
        };
        for (&(_, c), ids) in self.batches.iter().take_while(|((due, _), _)| *due <= t) {
            chunks.insert(c);
            for id in ids {
                let mut p = self.plants[id];
                p.account(t, config);
                if p.biomass == config.mature_biomass.get() && p.age_ticks < config.lifespan.get() {
                    chunks.extend(spread::candidates(p.position, habitat, 0).map(ChunkCoord::of));
                }
            }
        }
        chunks
    }

    /// Debit edible biomass at simulation decision time. Account elapsed growth before the bite,
    /// discarding any time spent at full size. A depleted plant becomes available on a later batch.
    /// Unknown, depleted or out-of-schedule targets yield no food.
    pub fn consume(&mut self, id: LifeId, requested: u16, t: u64, config: &EcologyConfig) -> u16 {
        let Some(p) = self.plants.get_mut(&id) else {
            return 0;
        };
        if requested == 0 || p.biomass == 0 || !(p.last_accounted..=p.next_update).contains(&t) {
            return 0;
        }
        p.account(t, config);
        let eaten = p.biomass.min(requested);
        p.biomass -= eaten;
        if p.biomass == 0 {
            self.edible.remove(id);
        }
        let at = p.position;
        self.changed_at(at);
        eaten
    }

    fn remove_plant(&mut self, id: LifeId, chunk: ChunkCoord) {
        let plant = self.plants.remove(&id).expect("due plant");
        self.logged(id, None);
        self.changed_at(plant.position);
        self.edible.remove(id);
        let sites = self.occupied.get_mut(&chunk).expect("inhabited chunk");
        sites.remove(&ChunkCoord::local_index(plant.position));
        if sites.is_empty() {
            self.occupied.remove(&chunk);
        }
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
    let mut parents = Vec::new();
    for ((_, chunk), mut ids) in due {
        ids.sort_unstable();
        let next = deadline(chunk.origin(), generator.seed, &config, t);
        for id in ids {
            let mut plant = state.plants[&id];
            plant.account(t, &config);
            if plant.age_ticks >= config.lifespan.get()
                || !soil.supports(store.tile(&generator, plant.position))
            {
                state.remove_plant(id, chunk);
                continue;
            }
            if state.plants[&id].biomass == 0 && plant.biomass > 0 {
                state.edible.insert(id, plant.position);
            }
            if plant.biomass == config.mature_biomass.get() {
                parents.push(id);
            }
            if plant.biomass != state.plants[&id].biomass {
                state.changed_at(plant.position);
            }
            plant.next_update = next;
            state.plants.insert(id, plant);
            state.batches.entry((next, chunk)).or_default().push(id);
        }
    }
    spread::disperse(
        &mut state, parents, &generator, &mut store, &soil, &config, t,
    );
}
