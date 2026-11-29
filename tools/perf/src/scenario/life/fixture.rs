use super::ScenarioError;
use bevy_app::App;
use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_server::{
    ClientMessage, ServerConfig, ServerMessage, add_protocol, build_fresh_server_app,
    build_server_app,
};
use noumena_sim::ecology::{EcologyConfig, EcologyState, seed_animals, seed_habitat};
use noumena_world::{ChunkStore, DEFAULT_ZOOM, REFERENCE_VIEWPORT, VIEW_LEVELS_BELOW, view_region};
use std::sync::mpsc::{self, Receiver};

pub(super) fn seeded(config: &ServerConfig, name: &str) -> Result<App, ScenarioError> {
    if name == "ecology-soak" {
        return Ok(build_fresh_server_app(config)?);
    }
    let cfg = EcologyConfig {
        habitat_side: 384,
        initial_plants: if name == "animals-10k" {
            20_000
        } else {
            50_000
        },
        initial_animals: if name == "plants-50k" { 0 } else { 10_000 },
        plants_per_chunk: 512,
        animals_per_chunk: 128,
        ..Default::default()
    };
    let mut app = build_server_app(config);
    let mut state = EcologyState::default();
    app.world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| -> Result<(), String> {
            seed_habitat(w.resource(), &mut store, w.resource(), &cfg, &mut state, 0)?;
            seed_animals(w.resource(), &mut store, w.resource(), &cfg, &mut state, 0)?;
            Ok(())
        })?;
    app.insert_resource(state).insert_resource(cfg);
    Ok(app)
}

pub(super) fn subscribe(app: &mut App) -> Result<(Receiver<ServerMessage>, IVec3), ScenarioError> {
    let (commands, rx) = mpsc::channel();
    let (tx, replies) = mpsc::channel();
    add_protocol(app, rx, tx);
    let ServerMessage::WorldReset {
        view: Some(focus), ..
    } = replies.try_recv()?
    else {
        return Err("missing populated fresh camera".into());
    };
    let (min, max) = view_region(
        focus.truncate().as_vec2(),
        DEFAULT_ZOOM,
        REFERENCE_VIEWPORT,
        focus.z,
        VIEW_LEVELS_BELOW,
    );
    commands.send(ClientMessage::ViewRegion { min, max })?;
    Ok((replies, focus))
}
