use super::candidate;
use crate::{ServerConfig, build_server_app};
use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_liquid::LiquidState;
use noumena_mod_host::package::PackageSet;
use noumena_sim::{SimSpeed, ecology::RequestedView, world::modding::session};
use noumena_world::{ChunkStore, MaterialRegistry, WorldConfig, WorldGen};
use std::sync::Arc;

fn fresh(
    generator: WorldGen,
    mut materials: MaterialRegistry,
    speed: SimSpeed,
    mut set: PackageSet,
) -> Result<World, String> {
    set.restore_names(&[]).map_err(|e| e.to_string())?;
    let defs = candidate::materials(&set);
    materials = MaterialRegistry::rebuild(&materials.ids(), &defs).map_err(|e| e.to_string())?;
    for def in defs {
        materials.register(def).map_err(|e| e.to_string())?;
    }
    let mut store = ChunkStore::default();
    let (cfg, state) =
        noumena_sim::ecology::seed_session(&set, &generator, &mut store, &materials)?;
    let mut world = session::candidate_world(generator, materials, store, 0, speed);
    world.insert_resource(cfg);
    world.insert_resource(state);
    world.insert_resource(RequestedView::default());
    session::initialize_session(&mut world, Arc::new(set), None)?;
    Ok(world)
}

/// Start the selected world directly; loading need never run fresh initializers.
pub fn build_configured_server_app(config: &ServerConfig) -> Result<App, String> {
    if let Some(path) = &config.startup_save {
        let mut app = build_server_app(config);
        super::load_world(app.world_mut(), path)
            .map_err(|e| format!("cannot load {}: {e}", path.display()))?;
        return Ok(app);
    }
    build_fresh_server_app(config)
}

pub fn build_fresh_server_app(config: &ServerConfig) -> Result<App, String> {
    let set = noumena_sim::base_packages(&config.mod_paths).map_err(|e| e.to_string())?;
    build_fresh_server_app_with_packages(config, set)
}

pub fn build_fresh_server_app_with_packages(
    config: &ServerConfig,
    set: PackageSet,
) -> Result<App, String> {
    config.world.validate().map_err(|e| e.to_string())?;
    let mut app = build_server_app(config);
    // The unpublished App already generated this continent. Move its resources into
    // the candidate so startup needs only one terrain generation before admission.
    let world = app.world_mut();
    let generator = world
        .remove_resource::<WorldGen>()
        .expect("installed world generator");
    let materials = world
        .remove_resource::<MaterialRegistry>()
        .expect("installed materials");
    let candidate = fresh(generator, materials, config.speed, set)?;
    candidate::publish(app.world_mut(), candidate, LiquidState::default());
    app.insert_resource(super::CameraAnchor::fresh(app.world()));
    Ok(app)
}

pub(crate) fn new_world(world: &mut World, seed: u64, config: WorldConfig) -> Result<(), String> {
    let set = session::selected_packages(world)?;
    let mut materials = MaterialRegistry::default();
    let generator = WorldGen::new(seed, config, &mut materials).map_err(|e| e.to_string())?;
    let candidate = fresh(generator, materials, *world.resource::<SimSpeed>(), set)?;
    candidate::publish(world, candidate, LiquidState::default());
    world.insert_resource(super::CameraAnchor::fresh(world));
    crate::protocol::reset_stream(world);
    Ok(())
}
