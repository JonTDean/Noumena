//! Tracks the tiles actually sent to the client.

use std::collections::BTreeSet;
use std::sync::mpsc::Sender;

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_sim::ViewChunks;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord, ChunkStore, WorldGen};

use super::ServerMessage;
use super::region::{Frontier, Region, Slice};

const SLICES_PER_UPDATE: usize = 64;
const TILES_PER_SLICE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

#[derive(Default, Resource)]
pub(super) struct Stream {
    frontier: Frontier,
    sent: BTreeSet<Slice>,
}

impl Stream {
    pub fn set_view(&mut self, world: &mut World, min: IVec3, max: IVec3) {
        let bounds =
            Region::clip(min, max, &world.resource::<WorldGen>().config).map(|(bounds, _)| bounds);
        if !self.frontier.set_region(bounds) {
            return;
        }
        self.sent
            .retain(|slice| bounds.is_some_and(|region| region.contains(*slice)));
        world.resource_mut::<ViewChunks>().0 =
            self.sent.iter().map(|slice| slice.coord()).collect();
    }

    pub fn update(&mut self, world: &mut World, tx: &Sender<ServerMessage>) {
        world.resource_scope(|world, mut store: Mut<ChunkStore>| {
            let world_gen = world.resource::<WorldGen>();
            let mut viewed = Vec::new();
            for _ in 0..SLICES_PER_UPDATE {
                let Some(slice) = self.frontier.next() else {
                    break;
                };
                if !self.sent.insert(slice) {
                    continue;
                }
                let tiles = read_slice(&mut store, world_gen, slice);
                let coord = slice.coord();
                let _ = tx.send(ServerMessage::ChunkSlice {
                    coord,
                    level: slice.level,
                    tiles,
                });
                viewed.push(coord);
            }
            world.resource_mut::<ViewChunks>().0.extend(viewed);
        });
    }
}

fn read_slice(store: &mut ChunkStore, world_gen: &WorldGen, slice: Slice) -> Vec<u32> {
    let at = ChunkCoord::local_index(IVec3::new(0, 0, slice.level));
    let chunk = store.chunk(world_gen, slice.coord());
    (at..at + TILES_PER_SLICE)
        .map(|i| chunk.get(i).bits())
        .collect()
}
