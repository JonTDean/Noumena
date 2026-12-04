//! Mods read terrain through the transaction overlay, only inside the footprint each system
//! declares as it plans; a read outside it refuses the system's whole batch.
mod former;

use crate::{disabled, fixtures::app, status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use former::{Former, chunk, coord};
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_world::{ChunkStore, Tile, WorldGen};

const INSIDE: IVec3 = IVec3::new(5, 6, 1);

fn tile_at(app: &mut App, position: IVec3) -> Tile {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        store.tile(world.resource::<WorldGen>(), position)
    })
}

#[test]
fn mods_read_terrain_only_inside_their_footprint() {
    let former = Former {
        at: 1,
        footprint: vec![chunk(INSIDE)],
        reads: vec![coord(INSIDE)],
        ..Former::default()
    };
    let mut app = app(former.clone());
    let before = tile_at(&mut app, INSIDE).bits();
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(former.seen.lock().unwrap()[..], [[before], [before]]);
    // One chunk over, outside the footprint, the read faults the system.
    let outside = Former {
        reads: vec![coord(INSIDE + IVec3::new(32, 0, 0))],
        ..former
    };
    let mut app = crate::fixtures::app(outside);
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Footprint, 1));
}
