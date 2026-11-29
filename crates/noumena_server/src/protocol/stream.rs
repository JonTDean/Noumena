//! Tracks the tiles actually sent to the client and diffs dirty slices against that copy.

use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_sim::ViewChunks;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, ChunkStore, WorldGen};

use super::ServerMessage;
use super::region::{Frontier, Region, Slice};

const SLICES_PER_UPDATE: usize = 64;
const TILES_PER_SLICE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

#[derive(Default, Resource)]
pub(super) struct Stream {
    frontier: Frontier,
    sent: BTreeMap<Slice, Vec<u32>>,
    pub view: IVec3,
    pub reset_status: bool,
}

impl Stream {
    pub fn set_view(&mut self, world: &mut World, min: IVec3, max: IVec3) {
        let region = Region::clip(min, max, &world.resource::<WorldGen>().config);
        let bounds = region.map(|(bounds, centre)| {
            self.view = centre;
            bounds
        });
        if !self.frontier.set_region(bounds) {
            return;
        }
        self.sent
            .retain(|slice, _| bounds.is_some_and(|region| region.contains(*slice)));
        world.resource_mut::<ViewChunks>().0 =
            self.sent.keys().map(|slice| slice.coord()).collect();
    }

    pub fn reset(&mut self, view: IVec3) {
        *self = Self {
            view,
            reset_status: true,
            ..Default::default()
        };
    }

    pub fn update(&mut self, world: &mut World, tx: &Sender<ServerMessage>) {
        world.resource_scope(|world, mut store: Mut<ChunkStore>| {
            let world_gen = world.resource::<WorldGen>();
            let delta_budget = if self.frontier.is_empty() {
                SLICES_PER_UPDATE
            } else {
                SLICES_PER_UPDATE / 2
            };
            let used = self.send_deltas(tx, &mut store, world_gen, delta_budget);
            let mut viewed = Vec::new();
            for _ in used..SLICES_PER_UPDATE {
                let Some(slice) = self.frontier.next() else {
                    break;
                };
                let tiles = read_slice(&mut store, world_gen, slice);
                let coord = slice.coord();
                let _ = tx.send(ServerMessage::ChunkSlice {
                    coord,
                    level: slice.level,
                    tiles: tiles.clone(),
                });
                self.sent.insert(slice, tiles);
                viewed.push(coord);
            }
            world.resource_mut::<ViewChunks>().0.extend(viewed);
        });
    }

    fn send_deltas(
        &mut self,
        tx: &Sender<ServerMessage>,
        store: &mut ChunkStore,
        world_gen: &WorldGen,
        budget: usize,
    ) -> usize {
        for used in 0..budget {
            let Some((coord, local)) = store.take_dirty_level() else {
                return used;
            };
            let slice = Slice {
                level: coord.0.z * CHUNK_SIZE_Z + local as i32,
                x: coord.0.x,
                y: coord.0.y,
            };
            let Some(previous) = self.sent.get_mut(&slice) else {
                continue;
            };
            let tiles = read_slice(store, world_gen, slice);
            let changes: Vec<_> = previous
                .iter()
                .zip(&tiles)
                .enumerate()
                .filter(|(_, (old, new))| old != new)
                .map(|(index, (_, &new))| (index as u16, new))
                .collect();
            if !changes.is_empty() {
                let _ = tx.send(ServerMessage::SliceDelta {
                    coord: slice.coord(),
                    level: slice.level,
                    changes,
                });
                *previous = tiles;
            }
        }
        budget
    }
}

fn read_slice(store: &mut ChunkStore, world_gen: &WorldGen, slice: Slice) -> Vec<u32> {
    let at = ChunkCoord::local_index(IVec3::new(0, 0, slice.level));
    let chunk = store.chunk(world_gen, slice.coord());
    (at..at + TILES_PER_SLICE)
        .map(|i| chunk.get(i).bits())
        .collect()
}
