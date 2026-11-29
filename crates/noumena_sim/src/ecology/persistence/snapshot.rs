use super::*;
use crate::ecology::AnimalActivity;

/// Captures only future-affecting state. Records are emitted in stable ID order.
pub fn snapshot(
    state: &EcologyState,
    config: &EcologyConfig,
    view: RequestedView,
) -> disk::EcologyData {
    disk::EcologyData {
        config: config.into(),
        last_id: state.last_id(),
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
            .map(|(&id, p)| disk::Plant {
                id,
                species: p.species as u8,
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
            .map(|(&id, a)| disk::Animal {
                id,
                species: a.species as u8,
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
