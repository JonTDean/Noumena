use bevy_ecs::prelude::*;
use noumena_mod_host::package::PackageSet;
use noumena_sim::ModRuntime;

#[derive(Resource)]
struct UnmountedPackages(PackageSet);

/// Unseeded app builders may serve an explicitly installed ecology before their first tick.
pub(in crate::protocol) fn prepare(world: &mut World) -> Result<(), String> {
    if !world.contains_resource::<ModRuntime>() {
        let roots = world
            .get_resource::<crate::persistence::PackageRoots>()
            .map_or(&[][..], |roots| roots.0.as_slice());
        if !roots.is_empty() {
            return Err("external packages must be mounted before connecting the protocol: load a save or use build_fresh_server_app".into());
        }
        let set = noumena_sim::base_packages(&[]).map_err(|e| e.to_string())?;
        world.insert_resource(UnmountedPackages(set));
    }
    Ok(())
}

pub(in crate::protocol) fn packages(world: &World) -> &PackageSet {
    world
        .get_resource::<ModRuntime>()
        .map(ModRuntime::packages)
        .unwrap_or_else(|| &world.resource::<UnmountedPackages>().0)
}
