//! Terrain and liquid changes, including cross-slice ground-height dependencies.

use bevy::prelude::*;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, Shape, Tile};

use super::{SliceKey, SliceStore};
use crate::render::{RenderView, fade::FADE_LEVELS};

#[derive(Default)]
pub(super) struct LayerChanges {
    pub(super) terrain: bool,
    pub(super) shading: bool,
    pub(super) liquid: bool,
}

pub(super) struct ReceivedSlice {
    pub(super) tiles: Vec<Tile>,
    pub(super) changes: LayerChanges,
}

impl ReceivedSlice {
    pub(super) fn new(tiles: Vec<Tile>) -> Self {
        Self {
            tiles,
            changes: LayerChanges {
                terrain: true,
                liquid: true,
                shading: false,
            },
        }
    }

    pub(super) fn apply(
        &mut self,
        updates: impl IntoIterator<Item = (usize, Tile)>,
    ) -> TerrainImpact {
        let mut impact = TerrainImpact::default();
        for (index, tile) in updates {
            let previous = std::mem::replace(&mut self.tiles[index], tile);
            self.changes.liquid |= previous.liquid_kind() != tile.liquid_kind()
                || previous.liquid_depth() != tile.liquid_depth();
            if previous.shape() != tile.shape() || previous.material() != tile.material() {
                self.changes.terrain = true;
                if (previous.shape() == Shape::Open) != (tile.shape() == Shape::Open) {
                    impact.mark(index);
                }
            }
        }
        impact
    }
}

/// Chunk offsets whose terrain could sample a changed ground-height column.
#[derive(Default)]
pub(super) struct TerrainImpact([bool; 9]);

impl TerrainImpact {
    pub(super) fn from_tiles(tiles: &[Tile]) -> Self {
        let mut impact = Self::default();
        for (index, tile) in tiles.iter().enumerate() {
            if tile.shape() != Shape::Open {
                impact.mark(index);
            }
        }
        impact
    }

    fn mark(&mut self, index: usize) {
        let side = CHUNK_SIZE_XY as usize;
        // The middle slot is this chunk. A boundary tile also reaches its neighbour.
        let span = |cell| usize::from(cell != 0)..=1 + usize::from(cell == side - 1);
        for y in span(index / side) {
            for x in span(index % side) {
                self.0[y * 3 + x] = true;
            }
        }
    }
}

impl SliceStore {
    pub(super) fn invalidate_terrain(&mut self, (coord, level): SliceKey, impact: TerrainImpact) {
        for (index, affected) in impact.0.into_iter().enumerate() {
            if !affected {
                continue;
            }
            let x = coord.0.x + (index % 3) as i32 - 1;
            let y = coord.0.y + (index / 3) as i32 - 1;
            for level in level..=level.saturating_add(FADE_LEVELS) {
                let chunk = ChunkCoord(IVec3::new(x, y, level.div_euclid(CHUNK_SIZE_Z)));
                if let Some(slice) = self.slices.get_mut(&(chunk, level)) {
                    slice.changes.shading = true;
                }
            }
        }
    }

    pub(super) fn evict(&mut self, view: RenderView) {
        let mut removed = Vec::new();
        self.slices.retain(|&key, slice| {
            let visible = view.contains(key.0, key.1);
            if !visible {
                removed.push((key, TerrainImpact::from_tiles(&slice.tiles)));
            }
            visible
        });
        for (key, impact) in removed {
            self.invalidate_terrain(key, impact);
        }
    }
}
