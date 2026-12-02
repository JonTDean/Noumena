use super::*;
use crate::ecology::AnimalActivity;

/// Captures only future-affecting state. Records are emitted in stable ID order. Format 2 can
/// hold only the base species, as legacy zero; any other species is refused, so a save never
/// loses it.
pub fn snapshot(
    state: &EcologyState,
    config: &EcologyConfig,
    view: RequestedView,
) -> Result<disk::EcologyData, &'static str> {
    let base = state.base();
    let legacy = |species, base| match species == base {
        true => Ok(0),
        false => Err("format 2 can save only the base species"),
    };
    Ok(disk::EcologyData {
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
            .map(|(&id, p)| -> Result<_, &'static str> {
                Ok(disk::Plant {
                    id,
                    species: legacy(p.species, base.grass)?,
                    position: p.position.to_array(),
                    age_ticks: p.age_ticks,
                    biomass: p.biomass,
                    growth_remainder: p.growth_remainder,
                    last_accounted: p.last_accounted,
                    next_update: p.next_update,
                })
            })
            .collect::<Result<_, _>>()?,
        animals: state
            .animals()
            .iter()
            .map(|(&id, a)| -> Result<_, &'static str> {
                Ok(disk::Animal {
                    id,
                    species: legacy(a.species, base.grazer)?,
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
            })
            .collect::<Result<_, _>>()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::{Animal, BaseSpecies, Plant};
    use noumena_mod_sdk::SpeciesId;

    #[test]
    fn format_2_saves_only_the_base_species_as_legacy_zero() {
        let plant = |species, x| Plant {
            species,
            position: IVec3::new(x, 0, 0),
            biomass: 1,
            age_ticks: 0,
            growth_remainder: 0,
            last_accounted: 0,
            next_update: 1,
        };
        let (config, view) = (EcologyConfig::default(), RequestedView::default());
        let mut state = EcologyState::default();
        state.insert_plant(1, plant(BaseSpecies::default().grass, 0));
        let data = snapshot(&state, &config, view).expect("only base species");
        assert_eq!(data.plants[0].species, 0);
        // Saved as a byte, species 300 would come back as 44.
        state.insert_plant(2, plant(SpeciesId(300), 1));
        assert!(snapshot(&state, &config, view).is_err());
        // Animals are checked the same way, against the base grazer.
        let mut herd = EcologyState::default();
        let animal = |species| Animal::founder(0, IVec3::ZERO, 0, species);
        herd.herd.insert(1, animal(BaseSpecies::default().grazer));
        let data = snapshot(&herd, &config, view).expect("only base species");
        assert_eq!(data.animals[0].species, 0);
        herd.herd.insert(2, animal(SpeciesId(300)));
        assert!(snapshot(&herd, &config, view).is_err());
    }
}
