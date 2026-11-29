//! Reporting the server's progress: the status line, a status channel for the local
//! server, and a tick counter shared with the health endpoint.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;

use bevy_app::{App, PostUpdate};
use bevy_ecs::prelude::*;
use noumena_core::SimTick;
use noumena_sim::{SimSpeed, world_state_hash};
use serde::{Deserialize, Serialize};

/// The tick, world state hash and speed at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerStatus {
    pub tick: u64,
    pub state_hash: u64,
    pub speed: SimSpeed,
    pub plants: u64,
    pub grazers: u64,
}

impl fmt::Display for ServerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tick={} hash={:016x}", self.tick, self.state_hash)
    }
}

pub(crate) fn status_of(world: &mut World) -> Result<ServerStatus, String> {
    if let Err(error) = world
        .resource_mut::<noumena_world::ChunkStore>()
        .validate_hash_inputs()
    {
        noumena_sim::record_read_error(world, error);
        return Err(world.resource::<noumena_sim::WorldReadError>().0.clone());
    }
    let tick = world.resource::<SimTick>().get();
    let (plants, grazers) = world
        .resource::<noumena_sim::ecology::EcologyState>()
        .population_counts();
    Ok(ServerStatus {
        plants: plants as u64,
        grazers: grazers as u64,
        tick,
        state_hash: world_state_hash(world),
        speed: *world.resource::<SimSpeed>(),
    })
}

/// The server's current status.
pub fn status(app: &mut App) -> Result<ServerStatus, String> {
    status_of(app.world_mut())
}

/// Sends the status every `every_n_ticks` ticks. A closed receiver is ignored.
pub fn add_status_sender(app: &mut App, tx: Sender<ServerStatus>, every_n_ticks: u64) {
    let every = every_n_ticks.max(1);
    let mut last_sent: Option<u64> = None;
    app.add_systems(PostUpdate, move |world: &mut World| {
        let tick = world.resource::<SimTick>().get();
        if tick.is_multiple_of(every) && last_sent != Some(tick) {
            last_sent = Some(tick);
            if let Ok(status) = status_of(world) {
                let _ = tx.send(status);
            }
        }
    });
}

/// Mirrors the current tick into a shared counter, for the health endpoint.
pub fn add_tick_mirror(app: &mut App) -> Arc<AtomicU64> {
    let mirror = Arc::new(AtomicU64::new(0));
    let shared = Arc::clone(&mirror);
    app.add_systems(PostUpdate, move |tick: Res<SimTick>| {
        shared.store(tick.get(), Ordering::Relaxed);
    });
    mirror
}
