//! Messages shared by the embedded server and its client.

mod handler;
mod region;
mod stream;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender};

use bevy_app::{App, PostUpdate, Update};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_sim::{SimSpeed, SimUpdateSet};
use noumena_world::{ChunkCoord, WorldConfig};
use serde::{Deserialize, Serialize};

use self::stream::Stream;
use crate::ServerStatus;
use crate::status::status_of;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientMessage {
    /// Tile coordinates with an inclusive minimum and an exclusive maximum.
    ViewRegion {
        min: IVec3,
        max: IVec3,
    },
    SetSpeed(SimSpeed),
    Save(PathBuf),
    Load(PathBuf),
    NewWorld {
        seed: u64,
        config: WorldConfig,
    },
    DebugBreach(IVec3),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMessage {
    /// One 32 × 32 slice, x fastest, at an absolute world level.
    ChunkSlice {
        coord: ChunkCoord,
        level: i32,
        tiles: Vec<u32>,
    },
    /// Packed tile values indexed within the slice.
    SliceDelta {
        coord: ChunkCoord,
        level: i32,
        changes: Vec<(u16, u32)>,
    },
    Status(ServerStatus),
    SaveResult(Result<(), String>),
    LoadProgress {
        loaded: u32,
        total: u32,
    },
    LoadResult(Result<(), String>),
    /// The client must clear its slice cache and send a fresh ViewRegion.
    WorldReset {
        seed: u64,
        config: WorldConfig,
        materials: Vec<String>,
        /// Saved camera tile on load; fresh worlds use the client default.
        view: Option<IVec3>,
    },
    CommandRejected(String),
}

pub(crate) fn reset_stream(world: &mut World, view: IVec3) {
    if let Some(mut stream) = world.get_resource_mut::<Stream>() {
        stream.reset(view);
    }
}

const STATUS_EVERY_N_TICKS: u64 = 6;

/// Handles commands before simulation, then streams visible slices and status after simulation.
pub fn add_protocol(app: &mut App, rx: Receiver<ClientMessage>, tx: Sender<ServerMessage>) {
    handler::announce_world(app.world(), &tx, None);
    let mut rx = Mutex::new(rx);
    let replies = tx.clone();
    let mut last_status = None;
    app.init_resource::<Stream>()
        .add_systems(
            Update,
            (move |world: &mut World| {
                for message in rx
                    .get_mut()
                    .expect("exclusive protocol receiver")
                    .try_iter()
                {
                    handler::handle(world, &replies, message);
                }
            })
            .before(SimUpdateSet),
        )
        .add_systems(PostUpdate, move |world: &mut World| {
            let reset = world.resource_scope(|world, mut stream: Mut<Stream>| {
                stream.update(world, &tx);
                std::mem::take(&mut stream.reset_status)
            });
            let tick_bucket = world.resource::<SimTick>().get() / STATUS_EVERY_N_TICKS;
            let current = (tick_bucket, *world.resource::<SimSpeed>());
            if reset || last_status != Some(current) {
                last_status = Some(current);
                let _ = tx.send(ServerMessage::Status(status_of(world)));
            }
        });
}
