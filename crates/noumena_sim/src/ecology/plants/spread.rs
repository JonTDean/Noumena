use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, WorldGen};

use super::super::{
    EcologyConfig, EcologyState, Habitat, LifeId, Plant, seed::Soil, state::deadline,
};

const CARDINAL: [IVec3; 4] = [IVec3::X, IVec3::Y, IVec3::NEG_X, IVec3::NEG_Y];

pub(super) fn candidates(
    p: IVec3,
    habitat: Habitat,
    rotation: usize,
) -> impl Iterator<Item = IVec3> {
    (0..4)
        .map(move |i| p + CARDINAL[(i + rotation) % 4])
        .filter(move |q| habitat.contains(q.truncate()))
}

/// All deaths precede seed dispersal. Lower parent ID wins a contested tile or the last slot.
pub(super) fn disperse(
    state: &mut EcologyState,
    mut parents: Vec<LifeId>,
    generator: &WorldGen,
    store: &mut ChunkStore,
    soil: &Soil,
    config: &EcologyConfig,
    t: u64,
) {
    let Some(habitat) = state.habitat() else {
        return;
    };
    parents.sort_unstable();
    for id in parents {
        if state.last_id() == u64::MAX {
            break;
        } // The habitat can no longer issue a unique birth ID.
        let parent = state.plants[&id];
        let rotation =
            ((id ^ generator.seed ^ (t / u64::from(config.plant_interval.get()))) & 3) as usize;
        let available = candidates(parent.position, habitat, rotation).find(|p| {
            state.has_space(*p, config.plants_per_chunk) && soil.supports(store.tile(generator, *p))
        });
        if let Some(position) = available {
            state
                .add_plant(Plant {
                    species: parent.species,
                    position,
                    biomass: 1,
                    age_ticks: 0,
                    growth_remainder: 0,
                    last_accounted: t,
                    next_update: deadline(position, generator.seed, config, t),
                })
                .expect("ID availability checked before birth");
            state.changed_at(parent.position);
            let parent = state.plants.get_mut(&id).expect("living parent");
            parent.biomass -= config.mature_biomass.get().div_ceil(2);
            if parent.biomass == 0 {
                state.edible.remove(id);
            }
        }
    }
}

impl EcologyState {
    pub(super) fn has_space(&self, p: IVec3, cap: u16) -> bool {
        cap != 0
            && self.occupied.get(&ChunkCoord::of(p)).is_none_or(|sites| {
                sites.len() < usize::from(cap) && !sites.contains_key(&ChunkCoord::local_index(p))
            })
    }
}
