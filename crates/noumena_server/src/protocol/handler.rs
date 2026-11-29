//! Client commands are applied before the next simulation tick.

use std::sync::mpsc::Sender;

use bevy_ecs::prelude::*;
use noumena_sim::SimSpeed;
use noumena_world::{MaterialRegistry, WorldGen};

use super::{ClientMessage, ServerMessage, Stream};

pub(super) fn handle(world: &mut World, message: ClientMessage) {
    match message {
        ClientMessage::ViewRegion { min, max } => {
            world.resource_scope(|world, mut stream: Mut<Stream>| {
                stream.set_view(world, min, max);
            });
        }
        ClientMessage::SetSpeed(speed) => {
            world.insert_resource::<SimSpeed>(speed);
        }
    }
}

pub(super) fn announce_world(world: &World, tx: &Sender<ServerMessage>) {
    let world_gen = world.resource::<WorldGen>();
    let _ = tx.send(ServerMessage::WorldReset {
        seed: world_gen.seed,
        config: world_gen.config.clone(),
        materials: world.resource::<MaterialRegistry>().ids(),
    });
}
