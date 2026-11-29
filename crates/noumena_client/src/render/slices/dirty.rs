//! Terrain and liquid changes, including cross-slice ground-height dependencies.

use bevy::prelude::*;
use noumena_world::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, ChunkCoord, Shape, Tile};

use super::{SliceKey, SliceStore};
use crate::render::{RenderView, fade::FADE_LEVELS};

#[derive(Default)]
pub(super) struct LayerChanges {
    pub(super) terrain: bool,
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
                let ground_changed =
                    (previous.shape() == Shape::Open) != (tile.shape() == Shape::Open);
                impact.mark(index, ground_changed);
            }
        }
        impact
    }
}

/// The distance upward to invalidate at each offset in the 3 × 3 chunk neighbourhood.
#[derive(Default)]
pub(super) struct TerrainImpact([Option<i32>; 9]);

impl TerrainImpact {
    pub(super) fn all() -> Self {
        Self([Some(FADE_LEVELS); 9])
    }

    fn mark(&mut self, index: usize, ground_changed: bool) {
        let side = CHUNK_SIZE_XY as usize;
        let levels = if ground_changed { FADE_LEVELS } else { 0 };
        let span = |cell| usize::from(cell != 0)..=1 + usize::from(cell == side - 1);
        for y in span(index / side) {
            for x in span(index % side) {
                let reach = &mut self.0[y * 3 + x];
                *reach = (*reach).max(Some(levels));
            }
        }
    }
}

impl SliceStore {
    pub(super) fn invalidate_terrain(&mut self, (coord, level): SliceKey, impact: TerrainImpact) {
        for (index, reach) in impact.0.into_iter().enumerate() {
            let Some(reach) = reach else { continue };
            let x = coord.0.x + (index % 3) as i32 - 1;
            let y = coord.0.y + (index / 3) as i32 - 1;
            for level in level..=level.saturating_add(reach) {
                let chunk = ChunkCoord(IVec3::new(x, y, level.div_euclid(CHUNK_SIZE_Z)));
                if let Some(slice) = self.slices.get_mut(&(chunk, level)) {
                    slice.changes.terrain = true;
                }
            }
        }
    }

    pub(super) fn evict(&mut self, view: RenderView) {
        let mut removed = Vec::new();
        self.slices.retain(|&key, _| {
            let visible = view.contains(key.0, key.1);
            if !visible {
                removed.push(key);
            }
            visible
        });
        for key in removed {
            self.invalidate_terrain(key, TerrainImpact::all());
        }
    }
}
