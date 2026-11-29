//! Received slice data, indexed by chunk coordinate and absolute world level.

mod mesh;

pub use mesh::{liquid_mesh, terrain_mesh};
use std::collections::HashMap;

use bevy::prelude::*;
use noumena_server::ServerMessage;
use noumena_world::{
    CHUNK_SIZE_XY, ChunkCoord, MaterialIndex, MaterialRegistry, Tile, base_materials,
};

use super::RenderView;
use crate::ServerMessages;

const TILES_PER_SLICE: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

type SliceKey = (ChunkCoord, i32);

#[derive(Resource)]
pub struct SliceStore {
    slices: HashMap<SliceKey, Vec<Tile>>,
    colors: Vec<[u8; 3]>,
}

impl Default for SliceStore {
    fn default() -> Self {
        Self {
            slices: HashMap::new(),
            colors: base_materials().into_iter().map(|def| def.color).collect(),
        }
    }
}

impl SliceStore {
    #[must_use]
    pub fn tiles(&self, coord: ChunkCoord, level: i32) -> Option<&[Tile]> {
        self.slices.get(&(coord, level)).map(Vec::as_slice)
    }

    #[must_use]
    pub fn stack(&self, level: i32) -> SliceStack<'_> {
        SliceStack { store: self, level }
    }

    fn decode(&self, bits: u32) -> Option<Tile> {
        let tile = Tile::from_bits(bits).ok()?;
        (usize::from(tile.material().0) < self.colors.len()).then_some(tile)
    }

    fn reset(&mut self, materials: &[String]) {
        self.slices.clear();
        self.colors.clear();
        match MaterialRegistry::rebuild(materials, &base_materials()) {
            Ok(registry) if registry.ids().len() == materials.len() => {
                self.colors = (0..materials.len())
                    .map(|index| registry.def(MaterialIndex(index as u16)).color)
                    .collect();
            }
            Ok(_) => warn!("world reset contained duplicate material IDs"),
            Err(error) => warn!("world reset material registry: {error}"),
        }
    }

    fn replace(&mut self, key: SliceKey, packed: &[u32]) {
        if packed.len() == TILES_PER_SLICE
            && let Some(tiles) = packed.iter().map(|&bits| self.decode(bits)).collect()
        {
            self.slices.insert(key, tiles);
        }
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
            && let Some(tiles) = self.slices.get_mut(&key)
        {
            for (index, tile) in changes {
                tiles[index] = tile;
            }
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
) {
    if view.is_changed() {
        store
            .slices
            .retain(|&(coord, level), _| view.contains(coord, level));
    }
    for message in &messages.0 {
        match message {
            ServerMessage::WorldReset { materials, .. } => store.reset(materials),
            ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } if view.contains(*coord, *level) => {
                store.replace((*coord, *level), tiles);
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } if view.contains(*coord, *level) => {
                store.patch((*coord, *level), changes);
            }
            _ => {}
        }
    }
}
