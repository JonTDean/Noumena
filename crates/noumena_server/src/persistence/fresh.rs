use super::replace_world;
use crate::{ServerConfig, build_server_app};
use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_liquid::LiquidState;
use noumena_sim::{
    SimSpeed,
    ecology::{EcologyConfig, EcologyState, RequestedView, seed_animals, seed_habitat},
    reset_clock,
};
use noumena_world::{ChunkStore, MaterialRegistry, WorldConfig, WorldGen};

fn founders(
    generator: &WorldGen,
    registry: &MaterialRegistry,
    store: &mut ChunkStore,
    config: &EcologyConfig,
) -> Result<EcologyState, String> {
    let mut state = EcologyState::default();
    seed_habitat(generator, store, registry, config, &mut state, 0)?;
    seed_animals(generator, store, registry, config, &mut state, 0)?;
    Ok(state)
}

/// Starts a playable fresh world. Restore callers use the unseeded builder and load the save.
pub fn build_fresh_server_app(config: &ServerConfig) -> Result<App, String> {
    config.world.validate().map_err(|e| e.to_string())?;
    let mut app = build_server_app(config);
    let state = app
        .world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| {
            founders(w.resource(), w.resource(), &mut store, w.resource())
        })?;
    app.insert_resource(state);
    app.insert_resource(super::CameraAnchor::fresh(app.world()));
    Ok(app)
}

pub(crate) fn new_world(world: &mut World, seed: u64, config: WorldConfig) -> Result<(), String> {
    let mut registry = MaterialRegistry::default();
    let generator = WorldGen::new(seed, config, &mut registry).map_err(|e| e.to_string())?;
    let mut store = ChunkStore::default();
    let cfg = EcologyConfig::default();
    let state = founders(&generator, &registry, &mut store, &cfg)?;
    let speed = *world.resource::<SimSpeed>();
    reset_clock(world, seed, 0, speed);
    replace_world(world, generator, registry, store, LiquidState::default());
    world.insert_resource(cfg);
    world.insert_resource(state);
    world.insert_resource(RequestedView::default());
    world.insert_resource(super::CameraAnchor::fresh(world));
    crate::protocol::reset_stream(world);
    Ok(())
}
