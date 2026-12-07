use super::*;

/// Publish replacement code without rebuilding the world or resetting its pacing, faults or
/// planning clock. The exclusive caller cannot interleave a simulation phase with this swap.
pub fn reload_code(world: &mut World, selected: PackageSet) -> Result<(), String> {
    if !cfg!(debug_assertions) {
        return Err("reload requires a development build".into());
    }
    let active = world
        .get_resource::<ModRuntime>()
        .ok_or("no active package runtime")?;
    if active.planned.is_some() {
        return Err("reload requires a completed tick".into());
    }
    if let Some(error) = super::super::halt::clock_error(world) {
        return Err(error);
    }
    if !world.contains_resource::<WorldGrass>() {
        return Err("reload requires a reproducible package session".into());
    }
    let selected = Arc::new(active.packages.code_candidate(selected)?);
    let candidate = session_runtime(&selected)?;
    let tick = world.resource::<SimTick>().get();
    world.resource_scope(|world, mut active: Mut<ModRuntime>| {
        let mut lease = Lease::for_reload(world, selected.clone(), tick);
        let active = &mut *active;
        active.runtime.replace_code(
            &mut lease.slot,
            candidate,
            &active.packages,
            &selected,
            tick,
        )?;
        active.identity = selected.identity();
        active.packages = selected;
        Ok(())
    })
}
