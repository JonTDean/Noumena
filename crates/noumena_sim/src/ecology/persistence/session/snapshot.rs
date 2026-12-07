use super::*;
use crate::ecology::AnimalActivity;

pub fn snapshot_session(
    state: &EcologyState,
    config: &EcologyConfig,
    view: RequestedView,
) -> v3::EcologyData {
    v3::EcologyData {
        config: v3::Config {
            habitat_side: config.habitat_side,
            initial_plants: config.initial_plants,
            initial_animals: config.initial_animals,
            plants_per_chunk: config.plants_per_chunk,
            animals_per_chunk: config.animals_per_chunk,
        },
        habitat: state
            .habitat()
            .map(|b| (b.min.to_array(), b.max.to_array())),
        animals_seeded: state.animals_seeded(),
        view: view
            .bounds()
            .map(|(lo, hi)| (lo.0.to_array(), hi.0.to_array())),
        plants: state
            .plants()
            .iter()
            .map(|(&id, p)| v3::Plant {
                id,
                species: p.species.0,
                position: p.position.to_array(),
                age_ticks: p.age_ticks,
                biomass: p.biomass,
                growth_remainder: p.growth_remainder,
                last_accounted: p.last_accounted,
                next_update: p.next_update,
            })
            .collect(),
        animals: state
            .animals()
            .iter()
            .map(|(&id, a)| v3::Animal {
                id,
                species: a.species.0,
                position: a.position.to_array(),
                age_ticks: a.age_ticks,
                hunger: a.hunger,
                fatigue: a.fatigue,
                reproduce_after: a.reproduce_after,
                last_accounted: a.last_accounted,
                next_update: a.next_update,
                activity: match a.activity {
                    AnimalActivity::Wandering => disk::Activity::Wandering,
                    AnimalActivity::Seeking(target) => disk::Activity::Seeking(target),
                    AnimalActivity::Resting => disk::Activity::Resting,
                },
            })
            .collect(),
    }
}
