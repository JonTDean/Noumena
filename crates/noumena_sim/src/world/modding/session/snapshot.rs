use super::*;
pub(super) fn validate_candidate(
    world: &World,
    registry: &noumena_mod_host::package::Registry,
) -> Result<(), String> {
    let store = &world.resource::<ModStorage>().components;
    store.validate_restored(registry)?;
    let ecology = world.resource::<EcologyState>();
    for animal in ecology.animals().values() {
        if let crate::ecology::AnimalActivity::Seeking(id) = animal.activity
            && (id == 0 || id > store.last_entity_id())
        {
            return Err(format!("unissued seeking target {id}"));
        }
    }
    Ok(())
}

pub fn snapshot_mods(world: &mut World) -> Result<Envelope, String> {
    let grass = world
        .get_resource::<WorldGrass>()
        .ok_or("runtime without a reproducible package identity")?
        .0;
    if let Some(reason) = super::super::halt::clock_error(world) {
        return Err(reason);
    }
    let m = world
        .get_resource::<ModRuntime>()
        .ok_or("no installed mod runtime")?;
    if m.planned.is_some() {
        return Err("save requires a completed tick".into());
    }
    let packages = m.packages.clone();
    // Engine-side writes since the previous lease may have removed generic rows along with
    // their native entity or advanced the shared allocator. Reconcile before emitting either block.
    let tick = world.resource::<SimTick>().get();
    drop(Lease::take(
        world,
        packages.clone(),
        tick,
        false,
        Arc::default(),
    ));
    validate_candidate(world, packages.registry())?;
    let storage = world.resource::<ModStorage>();
    let state = world.resource::<ModRuntime>().state();
    Ok(Envelope {
        packages: packages.snapshot_packages(state),
        names: packages.registry().names().map(str::to_owned).collect(),
        systems: state.snapshot_systems(),
        last_id: storage.components.last_entity_id(),
        records: storage.components.saved_rows(),
        events: storage.events.snapshot(),
        grass_override: grass,
    })
}

/// Committed mod package states, system statuses and generic components.
pub(in crate::world::modding) fn hash_mods(world: &mut World, hash: &mut StateHasher) {
    let Some(mods) = world.get_resource::<ModRuntime>() else {
        return;
    };
    hash.write_bytes(&mods.identity.to_le_bytes());
    hash.write_bytes(&mods.state().fingerprint().to_le_bytes());
    let storage = world.resource::<ModStorage>();
    hash.write_bytes(&storage.events.fingerprint().to_le_bytes());
    let grass = world.get_resource::<WorldGrass>().and_then(|g| g.0);
    hash.write_u64(u64::from(grass.is_some()));
    if let Some(g) = grass {
        for n in [
            u64::from(g.plant_interval),
            g.growth_ticks.into(),
            g.mature_biomass.into(),
            g.lifespan.into(),
        ] {
            hash.write_u64(n);
        }
    }
    hash.write_bytes(&storage.components.fingerprint().to_le_bytes());
}
