use super::super::*;
/// Explicit fresh-world operation after establishing the plant habitat. Empty or extinct herds
/// retain their seeded marker. The bounded surface plan completes before any ID is issued.
pub fn seed_animals(
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
    config: &EcologyConfig,
    state: &mut EcologyState,
    t: u64,
) -> Result<SeedReport, String> {
    seed_profiled_animals(
        generator,
        store,
        registry,
        config,
        state,
        t,
        &super::profiles::default_grazer(),
    )
}

pub(super) fn seed_profiled_animals(
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
    config: &EcologyConfig,
    state: &mut EcologyState,
    t: u64,
    profile: &noumena_base_rules::profile::GrazerProfile,
) -> Result<SeedReport, String> {
    if state.animals_seeded() {
        return Err("animals already seeded".into());
    }
    let plan = SeedPlan::new(generator, config.habitat_side)?;
    if state.habitat() != Some(plan.habitat) {
        return Err("animal founders require established habitat".into());
    }
    let sites = plan
        .species_sites(
            store,
            registry,
            config.initial_animals,
            config.animals_per_chunk,
            b"grazer-site",
        )
        .map_err(|e| e.to_string())?;
    let placed = sites.len() as u32;
    state
        .last_id()
        .checked_add(u64::from(placed))
        .ok_or("ecology IDs exhausted")?;
    for position in sites {
        let id = state.allocate()?;
        state.changed_at(position);
        let founder = Animal::from_profile(profile, generator.seed, position, t, state.base.grazer);
        state.add_animal(id, founder);
    }
    state.herd.seeded = true;
    Ok(SeedReport {
        requested: config.initial_animals,
        placed,
    })
}
