//! Client commands are applied before the next simulation tick.

use std::sync::mpsc::Sender;

use bevy_ecs::prelude::*;
use noumena_sim::SimSpeed;
use noumena_world::{MaterialRegistry, WorldGen};

use super::{ClientMessage, ServerMessage, Stream};
use crate::persistence::{breach, load, new_world, save_world};

pub(super) fn handle(world: &mut World, tx: &Sender<ServerMessage>, message: ClientMessage) {
    match message {
        ClientMessage::ViewRegion { min, max } => {
            world.resource_scope(|world, mut stream: Mut<Stream>| {
                stream.set_view(world, min, max);
            });
        }
        ClientMessage::SetSpeed(speed) => {
            if noumena_sim::simulation_error(world).is_none() {
                world.insert_resource::<SimSpeed>(speed);
            }
        }
        ClientMessage::Save(path) => {
            let view = world.resource::<Stream>().view;
            let _ = tx.send(ServerMessage::SaveResult(save_world(world, &path, view)));
        }
        ClientMessage::Load(path) => {
            let result = load(world, &path, |loaded, total| {
                let _ = tx.send(ServerMessage::LoadProgress { loaded, total });
            });
            if let Ok((view, loaded, total)) = result {
                announce_world(world, tx, Some(view));
                let _ = tx.send(ServerMessage::LoadProgress { loaded, total });
            }
            let _ = tx.send(ServerMessage::LoadResult(result.map(|_| ())));
        }
        ClientMessage::NewWorld { seed, config } => match new_world(world, seed, config) {
            Ok(()) => announce_fresh(world, tx),
            Err(error) => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
        },
        ClientMessage::DebugBreach(pos) => match breach(world, pos) {
            Ok(()) => world.resource_mut::<Stream>().reset_status = true,
            Err(error) if !world.contains_resource::<noumena_sim::WorldReadError>() => {
                let _ = tx.send(ServerMessage::CommandRejected(error));
            }
            Err(_) => {}
        },
    }
}

pub(super) fn announce_fresh(world: &mut World, tx: &Sender<ServerMessage>) {
    let state = world.resource::<noumena_sim::ecology::EcologyState>();
    let focus = state.habitat().and_then(|habitat| {
        let center = habitat.min + (habitat.max - habitat.min) / 2;
        state
            .plants()
            .iter()
            .map(|(&id, p)| (id, p.position))
            .chain(state.animals().iter().map(|(&id, a)| (id, a.position)))
            .min_by_key(|(id, p)| (p.truncate().distance_squared(center), *id))
            .map(|(_, position)| position)
    });
    world.resource_mut::<Stream>().view = focus.unwrap_or_else(|| {
        let config = &world.resource::<WorldGen>().config;
        let last = bevy_math::IVec3::new(
            config.width as i32,
            config.depth as i32,
            config.levels as i32,
        ) - bevy_math::IVec3::ONE;
        noumena_world::default_view_anchor(config).min(last)
    });
    announce_world(world, tx, focus);
}

fn announce_world(world: &World, tx: &Sender<ServerMessage>, view: Option<bevy_math::IVec3>) {
    let world_gen = world.resource::<WorldGen>();
    let _ = tx.send(ServerMessage::WorldReset {
        seed: world_gen.seed,
        config: world_gen.config.clone(),
        materials: world.resource::<MaterialRegistry>().ids(),
        view,
    });
}
