//! Save and replace a complete server world at a tick boundary.

mod breach;
mod camera;
pub(crate) use camera::CameraAnchor;
pub use camera::camera_tile;
mod candidate;
pub use candidate::{Reloaded, materials as package_materials, reload_packages};
mod fresh;
#[derive(bevy_ecs::prelude::Resource)]
pub(crate) struct PackageRoots(pub Vec<std::path::PathBuf>);
pub(crate) use fresh::new_world;
pub use fresh::{
    build_configured_server_app, build_fresh_server_app, build_fresh_server_app_with_packages,
};

use std::collections::BTreeMap;
use std::path::Path;

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_liquid::{LiquidState, SETTLE_AFTER};
use noumena_save::{
    ColonySaveMeta, EventSaveMeta, SettlementSaveMeta, write_session_with_factions,
};
use noumena_sim::{SimSpeed, ecology::persistence::snapshot_session, world::modding::session};
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen, to_save};

#[cfg(feature = "dev")]
pub use breach::debug_breach;

pub(crate) fn debug_commands_allowed(world: &World) -> bool {
    cfg!(feature = "dev")
        || world
            .get_resource::<crate::DebugCommandsAllowed>()
            .is_some_and(|allowed| allowed.0)
}

pub(crate) fn breach(world: &mut World, pos: IVec3) -> Result<(), String> {
    if debug_commands_allowed(world) {
        breach::debug_breach(world, pos)
    } else {
        Err("debug breach requires local debug access or the dev feature".into())
    }
}

/// Saves the active world at its current tick.
pub fn save_world(world: &mut World, path: &Path, view: IVec3) -> Result<(), String> {
    if let Some(error) = world.get_resource::<noumena_sim::WorldReadError>() {
        return Err(error.0.clone());
    }
    session::ensure_base(world)?;
    let mods = session::snapshot_mods(world)?;
    let result = {
        let mut store = world.resource_mut::<ChunkStore>();
        let coords: Vec<_> = store.modified().map(|(coord, _)| coord).collect();
        store.prepare_readable_chunks(coords)
    };
    if let Err(error) = result {
        noumena_sim::record_read_error(world, &error);
        return Err(error);
    }
    let store = world.resource::<ChunkStore>();
    let data = to_save(
        world.resource::<WorldGen>(),
        world.resource::<MaterialRegistry>(),
        store,
        world.resource::<SimTick>().get(),
        world.resource::<SimSpeed>().as_u8(),
        view,
    )
    .map_err(|e| e.to_string())?;
    let awake = store.unsettled();
    let sleep: Vec<_> = world
        .resource::<LiquidState>()
        .quiet_ticks
        .iter()
        .filter(|(coord, _)| awake.contains(coord))
        .map(|(coord, &count)| (coord.0.to_array(), count))
        .collect();
    let ecology = snapshot_session(world.resource(), world.resource(), *world.resource());
    let worlds = crate::protocol::colony::snapshot_multi_world_meta(world);
    let factions = crate::protocol::colony::snapshot_faction_meta(world);
    write_session_with_factions(
        path,
        &data,
        &sleep,
        Some(&store.chunk_hashes()),
        &ecology,
        &mods,
        &ColonySaveMeta::default(),
        &EventSaveMeta::default(),
        &worlds,
        &SettlementSaveMeta::default(),
        &factions,
    )
    .map_err(|e| e.to_string())
}

/// Loads a save and returns its saved viewpoint. Failure leaves the current world in place.
pub fn load_world(world: &mut World, path: &Path) -> Result<IVec3, String> {
    load(world, path, |_, _| {}).map(|(view, _, _)| view)
}

pub(crate) fn load(
    world: &mut World,
    path: &Path,
    progress: impl FnMut(u32, u32),
) -> Result<(IVec3, u32, u32), String> {
    let set = if let Some(runtime) = world.get_resource::<noumena_sim::ModRuntime>() {
        runtime.packages().clone()
    } else if let Some(roots) = world.get_resource::<PackageRoots>() {
        noumena_sim::base_packages(&roots.0).map_err(|e| e.to_string())?
    } else {
        session::selected_packages(world)?
    };
    candidate::load(world, path, set, progress)
}

/// Load against an explicitly selected, validated package graph, including newer migration targets.
pub fn load_world_with_packages(
    world: &mut World,
    path: &Path,
    set: noumena_mod_host::package::PackageSet,
) -> Result<IVec3, String> {
    candidate::load(world, path, set, |_, _| {}).map(|(view, _, _)| view)
}

fn read_sleep(counters: &[([i32; 3], u16)], store: &ChunkStore) -> Result<LiquidState, String> {
    let awake = store.unsettled();
    let mut quiet_ticks = BTreeMap::new();
    for &(pos, count) in counters {
        let coord = ChunkCoord(IVec3::from_array(pos));
        if !awake.contains(&coord)
            || !(1..SETTLE_AFTER).contains(&count)
            || quiet_ticks.insert(coord, count).is_some()
        {
            return Err(format!("invalid liquid sleep counter for chunk {pos:?}"));
        }
    }
    Ok(LiquidState { quiet_ticks })
}
