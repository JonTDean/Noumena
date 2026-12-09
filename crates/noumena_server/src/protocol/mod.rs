//! Messages shared by the embedded server and its client.

pub mod colony;
pub use colony::{
    ColonySnapshot, EventsSnapshot, FactionsSnapshot, MultiClientHub, SettlementSnapshot,
    UiExtensionDescriptor, WorldsSnapshot, add_multiplayer, attach_cli_multiplayer, embark_world,
    inject_event_command, inject_faction_command, inject_player_command, inject_settlement_command,
    inject_world_command, project_colony, project_events, project_factions, project_settlement,
    project_worlds,
};
mod handler;
mod life;
pub use life::{
    EcologyPage, Inhabitant, LIFE_PAGE_SIZE, LifeState, MAX_LIFE_PAGE_BYTES, MAX_SLICE_LIFE,
};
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

/// Identifies one reload operation, including a rejected one. Allocate a fresh ID per request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReloadRequestId(u64);

impl ReloadRequestId {
    #[must_use]
    pub fn allocate() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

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
    /// Creates a new world at `site` and queues encoded [`noumena_mod_sdk::schema::PawnCommand`] founders.
    Embark {
        seed: u64,
        config: WorldConfig,
        site: IVec3,
        avatar_mode: bool,
        founders: Vec<Vec<u8>>,
    },
    /// Encoded [`noumena_mod_sdk::schema::PawnCommand`] injected into the next simulation tick.
    PlayerCommand(Vec<u8>),
    /// Encoded [`noumena_mod_sdk::schema::EventCommand`] (trigger, cancel, or mod UI action).
    EventCommand(Vec<u8>),
    /// Encoded [`noumena_mod_sdk::schema::worlds::WorldCommand`] (gate, words, travel, focus).
    WorldCommand(Vec<u8>),
    /// Encoded v0.5 Living Settlements command envelope payload (`<= 16 KiB`).
    SettlementCommand(Vec<u8>),
    /// Encoded v0.9 Factions & Conflict command (`NF01`).
    FactionCommand(Vec<u8>),
    DebugBreach(IVec3),
    /// Advance the simulation by `1..=100` ticks while paused (requires local/dev debug access).
    StepTicks(u64),
    ReloadMods {
        request: ReloadRequestId,
        expected_content: u128,
        /// A client recovering from content mismatch needs a fresh view baseline.
        refresh_view: bool,
    },
    /// Reannounce the active world and replace its subscription after a client-side mismatch.
    RefreshView,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMessage {
    /// Starts a slice subscription with 32 × 32 tiles, x fastest, at an absolute level.
    /// Its initial ecology is empty until subsequent pages replace it. Retained slices use deltas.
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
        content: u128,
        seed: u64,
        config: WorldConfig,
        materials: Vec<String>,
        /// Saved camera tile on load or a fresh habitat focus when populated.
        view: Option<IVec3>,
    },
    CommandRejected(String),
    EcologyPage(EcologyPage),
    ColonySnapshot(ColonySnapshot),
    EventsSnapshot(EventsSnapshot),
    WorldsSnapshot(WorldsSnapshot),
    SettlementSnapshot(SettlementSnapshot),
    FactionsSnapshot(FactionsSnapshot),
    VisibleHash {
        tick: u64,
        hash: u64,
    },
    ReloadResult {
        request: ReloadRequestId,
        result: Result<crate::Reloaded, String>,
        /// The server will send WorldReset immediately after this reply.
        baseline_follows: bool,
    },
}

pub(crate) fn reset_stream(world: &mut World) {
    if let Some(mut stream) = world.get_resource_mut::<Stream>() {
        stream.reset();
    }
}

const STATUS_EVERY_N_TICKS: u64 = 6;

/// Handles commands before simulation, then streams visible slices and status after simulation.
pub fn add_protocol(app: &mut App, rx: Receiver<ClientMessage>, tx: Sender<ServerMessage>) {
    app.init_resource::<Stream>();
    if !app
        .world()
        .contains_resource::<crate::persistence::CameraAnchor>()
    {
        app.insert_resource(crate::persistence::CameraAnchor::fresh(app.world()));
    }
    if let Err(error) = life::catalog::prepare(app.world_mut()) {
        let _ = tx.send(ServerMessage::CommandRejected(error));
        return;
    }
    handler::announce_world(app.world(), &tx);
    let mut rx = Mutex::new(rx);
    let replies = tx.clone();
    let mut last_status = None;
    app.add_systems(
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
            match status_of(world) {
                Ok(status) => {
                    let _ = tx.send(ServerMessage::Status(status));
                }
                Err(_) => world.resource_scope(|world, mut stream: Mut<Stream>| {
                    stream.report_error(world, &tx);
                }),
            }
            if let Some(s) = colony::project_colony(world) {
                let _ = tx.send(ServerMessage::ColonySnapshot(s));
            }
            if let Some(s) = colony::project_events(world) {
                let _ = tx.send(ServerMessage::EventsSnapshot(s));
            }
            if let Some(s) = colony::project_worlds(world) {
                let _ = tx.send(ServerMessage::WorldsSnapshot(s));
            }
            if let Some(s) = colony::project_settlement(world) {
                let _ = tx.send(ServerMessage::SettlementSnapshot(s));
            }
            if let Some(s) = colony::project_factions(world) {
                let _ = tx.send(ServerMessage::FactionsSnapshot(s));
            }
        }
    });
}
