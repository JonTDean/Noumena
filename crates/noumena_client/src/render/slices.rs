//! Received slice data, indexed by chunk coordinate and absolute world level.

mod dirty;
mod entities;
mod mesh;

use std::collections::HashMap;

use bevy::prelude::*;
use noumena_server::ServerMessage;
use noumena_world::{
    CHUNK_SIZE_XY, ChunkCoord, MaterialIndex, MaterialRegistry, Tile, base_materials,
};

use self::dirty::{ReceivedSlice, TerrainImpact};
pub(super) use self::entities::{RenderedSlices, spawn_or_update};
pub use self::mesh::{liquid_mesh, terrain_mesh};
use super::life::LifeStore;
use super::{AcceptedWorld, RenderView, WorldAnnouncement};
use crate::ServerMessages;
pub(super) use mesh::Geometry;

const TILES_PER_SLICE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

type SliceKey = (ChunkCoord, i32);

#[derive(Resource)]
pub struct SliceStore {
    slices: HashMap<SliceKey, ReceivedSlice>,
    generation: u64,
    colors: Vec<[u8; 3]>,
    accept_slices: bool,
}

impl Default for SliceStore {
    fn default() -> Self {
        Self {
            slices: HashMap::new(),
            generation: 0,
            colors: base_materials().into_iter().map(|def| def.color).collect(),
            accept_slices: true,
        }
    }
}

impl SliceStore {
    #[must_use]
    pub fn tiles(&self, coord: ChunkCoord, level: i32) -> Option<&[Tile]> {
        self.slices
            .get(&(coord, level))
            .map(|slice| slice.tiles.as_slice())
    }

    #[must_use]
    pub fn stack(&self, level: i32) -> SliceStack<'_> {
        SliceStack { store: self, level }
    }

    fn decode(&self, bits: u32) -> Option<Tile> {
        let tile = Tile::from_bits(bits).ok()?;
        (usize::from(tile.material().0) < self.colors.len()).then_some(tile)
    }

    fn reset(&mut self, materials: &[String]) -> bool {
        // Material indices after this reset belong to its palette, even if we reject it.
        self.accept_slices = false;
        let registry = match MaterialRegistry::rebuild(materials, &base_materials()) {
            Ok(registry) if registry.ids().len() == materials.len() => registry,
            Ok(_) => {
                warn!("world reset contained duplicate material IDs");
                return false;
            }
            Err(error) => {
                warn!("world reset material registry: {error}");
                return false;
            }
        };
        let colors = (0..materials.len())
            .map(|index| registry.def(MaterialIndex(index as u16)).color)
            .collect();
        self.slices.clear();
        self.generation = self.generation.wrapping_add(1);
        self.colors = colors;
        self.accept_slices = true;
        true
    }

    fn replace(&mut self, key: SliceKey, packed: &[u32]) -> bool {
        if packed.len() != TILES_PER_SLICE {
            return false;
        }
        let Some(tiles) = packed
            .iter()
            .map(|&bits| self.decode(bits))
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        let impact = if let Some(slice) = self.slices.get_mut(&key) {
            slice.apply(tiles.into_iter().enumerate())
        } else {
            self.slices.insert(key, ReceivedSlice::new(tiles));
            TerrainImpact::whole_slice()
        };
        self.invalidate_terrain(key, impact);
        true
    }

    fn patch(&mut self, key: SliceKey, packed: &[(u16, u32)]) {
        let changes = packed.iter().map(|&(index, bits)| {
            let index = usize::from(index);
            if index >= TILES_PER_SLICE {
                return None;
            }
            self.decode(bits).map(|tile| (index, tile))
        });
        if let Some(changes) = changes.collect::<Option<Vec<_>>>()
            && let Some(slice) = self.slices.get_mut(&key)
        {
            let impact = slice.apply(changes);
            self.invalidate_terrain(key, impact);
        }
    }
}

/// A view of the received tiles at and below an absolute level.
pub struct SliceStack<'a> {
    store: &'a SliceStore,
    pub(super) level: i32,
}

impl SliceStack<'_> {
    pub(super) fn tile_at(&self, position: IVec3) -> Option<Tile> {
        let coord = ChunkCoord::of(position);
        let xy_index = ChunkCoord::local_index(position) % TILES_PER_SLICE;
        self.store
            .tiles(coord, position.z)
            .map(|tiles| tiles[xy_index])
    }
}

pub(super) fn receive_slices(
    messages: Res<ServerMessages>,
    view: Res<RenderView>,
    mut store: ResMut<SliceStore>,
    mut accepted: ResMut<AcceptedWorld>,
    mut life: ResMut<LifeStore>,
) {
    for message in &messages.0 {
        match message {
            ServerMessage::WorldReset {
                seed,
                config,
                materials,
                view,
                ..
            } => {
                if store.reset(materials) {
                    life.reset();
                    accepted.0 = Some(WorldAnnouncement {
                        seed: *seed,
                        config: config.clone(),
                        saved_view: *view,
                    });
                }
            }
            ServerMessage::EcologyPage(page)
                if store.accept_slices
                    && view.contains(page.coord, page.level)
                    && store.tiles(page.coord, page.level).is_some() =>
            {
                life.receive(page)
            }
            ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } if store.accept_slices && view.contains(*coord, *level) => {
                let key = (*coord, *level);
                if store.replace(key, tiles) {
                    life.begin_subscription(key);
                }
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } if store.accept_slices && view.contains(*coord, *level) => {
                store.patch((*coord, *level), changes);
            }
            _ => {}
        }
    }
}

pub(super) fn evict_slices(view: Res<RenderView>, mut store: ResMut<SliceStore>) {
    if view.is_changed() {
        store.evict(*view);
    }
}
