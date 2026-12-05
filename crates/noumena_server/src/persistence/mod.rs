//! Save and replace a complete server world at a tick boundary.

#[cfg(feature = "dev")]
mod breach;
mod camera;
pub(crate) use camera::CameraAnchor;
pub use camera::camera_tile;
mod fresh;
pub use fresh::build_fresh_server_app;
pub(crate) use fresh::new_world;

use std::collections::BTreeMap;
use std::path::Path;

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_liquid::{LiquidState, SETTLE_AFTER};
use noumena_save::{SaveReader, write_save_ecology};
use noumena_sim::ecology::{
    AnimalNavigation,
    persistence::{prepare_resume, restore, snapshot},
};
use noumena_sim::{SimSpeed, ViewChunks, reset_clock};
use noumena_world::{
    ChunkCoord, ChunkStore, MaterialRegistry, WorldGen, base_materials,
    from_save_indexed_with_progress, to_save,
};

#[cfg(feature = "dev")]
pub use breach::debug_breach;

pub(crate) fn breach(world: &mut World, pos: IVec3) -> Result<(), String> {
    #[cfg(feature = "dev")]
    {
        debug_breach(world, pos)
    }
    #[cfg(not(feature = "dev"))]
    {
        let _ = (world, pos);
        Err("debug breach requires the dev feature".into())
    }
}

/// Saves the active world at its current tick.
pub fn save_world(world: &mut World, path: &Path, view: IVec3) -> Result<(), String> {
    if let Some(error) = world.get_resource::<noumena_sim::WorldReadError>() {
        return Err(error.0.clone());
    }
    // Format 2 holds no mod state: refuse rather than save the world without it.
    if world.contains_resource::<noumena_sim::ModRuntime>() {
        return Err("saving a world with mods installed needs save format 3".into());
    }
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
    // Checked before anything is written: format 2 must not lose a species.
    let ecology = snapshot(world.resource(), world.resource(), *world.resource())?;
    write_save_ecology(path, &data, &sleep, &store.chunk_hashes(), &ecology)
        .map_err(|e| e.to_string())
}

/// Loads a save and returns its saved viewpoint. Failure leaves the current world in place.
pub fn load_world(world: &mut World, path: &Path) -> Result<IVec3, String> {
    load(world, path, |_, _| {}).map(|(view, _, _)| view)
}

pub(crate) fn load(
    world: &mut World,
    path: &Path,
    mut progress: impl FnMut(u32, u32),
) -> Result<(IVec3, u32, u32), String> {
    let mut reader = SaveReader::open(path).map_err(|e| e.to_string())?;
    if reader.take_session().is_some() {
        return Err("format 3 requires a mod runtime restore".into());
    }
    let ecology = reader.take_ecology().ok_or("missing legacy ecology")?;
    let saved_speed = reader.header().speed;
    let speed = SimSpeed::from_u8(saved_speed)
        .ok_or_else(|| format!("invalid saved speed {saved_speed}"))?;
    let sleep = reader.liquid_sleep().to_vec();
    let mut last = None;
    let mut loaded = from_save_indexed_with_progress(reader, &base_materials(), |done, total| {
        if let Some((previous, count)) = last.replace((done, total)) {
            progress(previous, count);
        }
    })
    .map_err(|e| e.to_string())?;
    let (_, total) = last.unwrap_or((0, 0));
    let liquid = read_sleep(&sleep, &loaded.store)?;
    let (state, config, tier) = restore(ecology, &loaded.world_gen, loaded.tick)?;
    prepare_resume(
        &state,
        &config,
        &loaded.world_gen,
        &mut loaded.store,
        loaded.tick,
    )?;
    let checked = loaded.store.payload_reads() as u32;
    let view = loaded.view;
    reset_clock(world, loaded.world_gen.seed, loaded.tick, speed);
    replace_world(
        world,
        loaded.world_gen,
        loaded.registry,
        loaded.store,
        liquid,
    );
    world.insert_resource(state);
    world.insert_resource(config);
    world.insert_resource(tier);
    world.insert_resource(CameraAnchor(Some(view)));
    crate::protocol::reset_stream(world);
    Ok((view, checked, total))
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

fn replace_world(
    world: &mut World,
    generator: WorldGen,
    registry: MaterialRegistry,
    store: ChunkStore,
    liquid: LiquidState,
) {
    world.remove_resource::<noumena_sim::WorldReadError>();
    world.insert_resource(AnimalNavigation::default());
    world.insert_resource(generator);
    world.insert_resource(registry);
    world.insert_resource(store);
    world.insert_resource(liquid);
    world.resource_mut::<ViewChunks>().0.clear();
}
