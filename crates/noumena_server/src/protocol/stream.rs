//! Tracks the tiles actually sent to the client and diffs dirty slices against that copy.

use std::collections::BTreeMap;
use std::sync::mpsc::Sender;

use super::life::delivery::LifeStream;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_sim::{ViewChunks, ecology::EcologyState};
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, ChunkStore, CodecError, WorldGen};

use super::ServerMessage;
use super::region::{Frontier, Region, Slice};

const SLICES_PER_UPDATE: usize = 64;
const TILES_PER_SLICE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

#[derive(Default, Resource)]
pub(super) struct Stream {
    frontier: Frontier,
    life: LifeStream,
    sent: BTreeMap<Slice, Vec<u32>>,
    pub reset_status: bool,
    error_reported: bool,
    clock_error_reported: bool,
}

impl Stream {
    pub fn set_view(&mut self, world: &mut World, min: IVec3, max: IVec3) {
        let config = &world.resource::<WorldGen>().config;
        let region = Region::clip(min, max, config);
        world.insert_resource(noumena_sim::ecology::RequestedView::clipped(
            min, max, config,
        ));
        let bounds = region.map(|(bounds, _)| {
            // Persistence stores the camera's top level, independently of sorting's midpoint.
            let config = &world.resource::<WorldGen>().config;
            let extent = IVec3::new(
                config.width as i32,
                config.depth as i32,
                config.levels as i32,
            );
            let mut view = IVec3::from_array(std::array::from_fn(|axis| {
                ((i64::from(min[axis]) + i64::from(max[axis])).div_euclid(2))
                    .clamp(0, i64::from(extent[axis]) - 1) as i32
            }));
            view.z = max.z.min(extent.z) - 1;
            world.insert_resource(crate::persistence::CameraAnchor(Some(view)));
            bounds
        });
        if !self.frontier.set_region(bounds) {
            return;
        }
        self.life.retain(bounds);
        self.sent
            .retain(|slice, _| bounds.is_some_and(|region| region.contains(*slice)));
        world.resource_mut::<ViewChunks>().0 =
            self.sent.keys().map(|slice| slice.coord()).collect();
    }

    pub fn reset(&mut self) {
        *self = Self {
            reset_status: true,
            ..Default::default()
        };
    }

    #[must_use]
    pub(crate) fn sent_slices(&self) -> Vec<([i32; 3], Vec<u32>)> {
        self.sent
            .iter()
            .map(|(slice, tiles)| ([slice.x, slice.y, slice.level], tiles.clone()))
            .collect()
    }

    pub fn update(&mut self, world: &mut World, tx: &Sender<ServerMessage>) {
        if !self.clock_error_reported && world.contains_resource::<noumena_sim::ClockExhausted>() {
            let _ = tx.send(ServerMessage::CommandRejected(
                noumena_sim::CLOCK_EXHAUSTED.into(),
            ));
            self.clock_error_reported = true;
        }
        if self.report_error(world, tx) {
            return;
        }
        let changes = world.resource_mut::<EcologyState>().take_visible_changes();
        for (coord, mask) in changes {
            for local in 0..CHUNK_SIZE_Z {
                if mask & (1 << local) != 0 {
                    let slice = Slice {
                        level: coord.origin().z + local,
                        x: coord.0.x,
                        y: coord.0.y,
                    };
                    if self.sent.contains_key(&slice) {
                        self.life.queue(slice);
                    }
                }
            }
        }
        let terrain_budget = SLICES_PER_UPDATE - self.life.send(world, tx);
        let result = world.resource_scope(|world, mut store: Mut<ChunkStore>| {
            let world_gen = world.resource::<WorldGen>();
            let delta_budget = if self.frontier.is_empty() {
                terrain_budget
            } else {
                terrain_budget / 2
            };
            let used = self.send_deltas(tx, &mut store, world_gen, delta_budget)?;
            let mut viewed = Vec::new();
            for _ in used..terrain_budget {
                let Some(slice) = self.frontier.next() else {
                    break;
                };
                let tiles = read_slice(&mut store, world_gen, slice)?;
                let coord = slice.coord();
                let _ = tx.send(ServerMessage::ChunkSlice {
                    coord,
                    level: slice.level,
                    tiles: tiles.clone(),
                });
                self.sent.insert(slice, tiles);
                if world.resource::<EcologyState>().chunk_inhabited(coord) {
                    self.life.queue(slice);
                }
                viewed.push(coord);
            }
            world.resource_mut::<ViewChunks>().0.extend(viewed);
            Ok::<(), CodecError>(())
        });
        if let Err(error) = result {
            // A selected key may have left the frontier; no more work is consumed until a
            // successful Load/NewWorld resets the entire stream and clears the storage fault.
            noumena_sim::record_read_error(world, error);
            self.report_error(world, tx);
        }
    }

    pub(super) fn report_error(&mut self, world: &World, tx: &Sender<ServerMessage>) -> bool {
        if let Some(error) = world.get_resource::<noumena_sim::WorldReadError>() {
            if !self.error_reported {
                let _ = tx.send(ServerMessage::CommandRejected(error.0.clone()));
                self.error_reported = true;
            }
            true
        } else {
            false
        }
    }

    fn send_deltas(
        &mut self,
        tx: &Sender<ServerMessage>,
        store: &mut ChunkStore,
        world_gen: &WorldGen,
        budget: usize,
    ) -> Result<usize, CodecError> {
        for used in 0..budget {
            let Some((coord, local)) = store.take_dirty_level() else {
                return Ok(used);
            };
            let slice = Slice {
                level: coord.0.z * CHUNK_SIZE_Z + local as i32,
                x: coord.0.x,
                y: coord.0.y,
            };
            let Some(previous) = self.sent.get_mut(&slice) else {
                continue;
            };
            let tiles = read_slice(store, world_gen, slice)?;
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
        Ok(budget)
    }
}

fn read_slice(
    store: &mut ChunkStore,
    world_gen: &WorldGen,
    slice: Slice,
) -> Result<Vec<u32>, CodecError> {
    let at = ChunkCoord::local_index(IVec3::new(0, 0, slice.level));
    let chunk = store.try_chunk(world_gen, slice.coord())?;
    Ok((at..at + TILES_PER_SLICE)
        .map(|i| chunk.get(i).bits())
        .collect())
}
