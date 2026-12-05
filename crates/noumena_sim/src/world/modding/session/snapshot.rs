use super::*;
pub fn snapshot_mods(world: &mut World) -> Result<Envelope, String> {
    if let Some(reason) = mods_halted(world)
        && !world.contains_resource::<ModWatchdog>()
    {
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
    let storage = world.resource::<ModStorage>();
    let state = world.resource::<ModRuntime>().state();
    Ok(Envelope {
        packages: packages.snapshot_packages(state),
        names: packages.registry().names().map(str::to_owned).collect(),
        systems: state.snapshot_systems(),
        last_id: storage.components.last_entity_id(),
        records: storage.components.saved_rows(),
        events: storage.events.snapshot(),
        grass_override: world
            .get_resource::<WorldGrass>()
            .copied()
            .unwrap_or_default()
            .0,
    })
}
