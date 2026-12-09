//! LRU sprite-atlas cache for batched in-world pawn rendering and HUD portraits.

use super::{render_rgba, rgba_to_bevy_image};
use crate::render::character::catalog::{
    ActionState, CharacterSpec, Direction, parts::RenderOptions,
};
use bevy::prelude::*;
use std::collections::HashMap;

const ATLAS_COLS: u32 = 16;
const ATLAS_ROWS: u32 = 16;
const CELL_PX: u32 = 64;
const MAX_SLOTS: usize = (ATLAS_COLS * ATLAS_ROWS) as usize;
pub const ANIM_BUCKETS: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpriteCacheKey {
    pub appearance_hash: u64,
    pub direction: Direction,
    pub state: ActionState,
    pub bucket: u8,
}

#[derive(Resource)]
pub struct CharacterAtlasCache {
    pub atlas: Handle<Image>,
    pub material: Handle<ColorMaterial>,
    slots: HashMap<SpriteCacheKey, (usize, u64)>,
    portraits: HashMap<u64, Handle<Image>>,
    next_free: usize,
    use_clock: u64,
}

impl CharacterAtlasCache {
    pub fn init(images: &mut Assets<Image>, materials: &mut Assets<ColorMaterial>) -> Self {
        let w = ATLAS_COLS * CELL_PX;
        let h = ATLAS_ROWS * CELL_PX;
        let img = rgba_to_bevy_image(w, vec![0; (w * h * 4) as usize]);
        let atlas = images.add(img);
        let material = materials.add(ColorMaterial {
            texture: Some(atlas.clone()),
            ..default()
        });
        Self {
            atlas,
            material,
            slots: HashMap::new(),
            portraits: HashMap::new(),
            next_free: 0,
            use_clock: 0,
        }
    }

    /// Returns normalized UV bounds `[u0, v0, u1, v1]` in the shared atlas, baking on cache miss.
    pub fn uv_for(
        &mut self,
        spec: &CharacterSpec,
        direction: Direction,
        state: ActionState,
        time: f32,
        images: &mut Assets<Image>,
    ) -> [f32; 4] {
        let bucket = (((time.rem_euclid(state.period()) / state.period()) * f32::from(ANIM_BUCKETS))
            .floor() as u8)
            % ANIM_BUCKETS;
        let key = SpriteCacheKey {
            appearance_hash: spec.appearance_hash(),
            direction,
            state,
            bucket,
        };
        self.use_clock = self.use_clock.wrapping_add(1);
        let slot = if let Some((slot, stamp)) = self.slots.get_mut(&key) {
            *stamp = self.use_clock;
            *slot
        } else {
            let slot = self.allocate_slot();
            let sample_time = (f32::from(bucket) / f32::from(ANIM_BUCKETS)) * state.period();
            let opts = RenderOptions {
                resolution: CELL_PX,
                ..default()
            };
            let (_, rgba) = render_rgba(spec, direction, state, sample_time, &opts, false);
            if let Some(mut atlas) = images.get_mut(&self.atlas)
                && let Some(data) = atlas.data.as_mut()
            {
                let atlas_w = (ATLAS_COLS * CELL_PX) as usize;
                let gx = (slot as u32 % ATLAS_COLS) as usize * CELL_PX as usize;
                let gy = (slot as u32 / ATLAS_COLS) as usize * CELL_PX as usize;
                for row in 0..CELL_PX as usize {
                    let src = row * CELL_PX as usize * 4;
                    let dst = ((gy + row) * atlas_w + gx) * 4;
                    data[dst..dst + CELL_PX as usize * 4]
                        .copy_from_slice(&rgba[src..src + CELL_PX as usize * 4]);
                }
            }
            self.slots.insert(key, (slot, self.use_clock));
            slot
        };
        let col = (slot as u32 % ATLAS_COLS) as f32;
        let row = (slot as u32 / ATLAS_COLS) as f32;
        [
            col / ATLAS_COLS as f32,
            row / ATLAS_ROWS as f32,
            (col + 1.0) / ATLAS_COLS as f32,
            (row + 1.0) / ATLAS_ROWS as f32,
        ]
    }

    /// Returns a cached `64×64` portrait image handle for Colonist Bar / Dossier thumbnails.
    pub fn portrait_for(
        &mut self,
        spec: &CharacterSpec,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        let hash = spec.appearance_hash();
        if let Some(h) = self.portraits.get(&hash) {
            return h.clone();
        }
        let opts = RenderOptions {
            resolution: 64,
            ..default()
        };
        let (sz, rgba) = render_rgba(spec, Direction::South, ActionState::Idle, 0.0, &opts, true);
        let handle = images.add(rgba_to_bevy_image(sz, rgba));
        if self.portraits.len() >= 128 {
            self.portraits.clear();
        }
        self.portraits.insert(hash, handle.clone());
        handle
    }

    fn allocate_slot(&mut self) -> usize {
        if self.next_free < MAX_SLOTS {
            let s = self.next_free;
            self.next_free += 1;
            return s;
        }
        let oldest = self
            .slots
            .iter()
            .min_by_key(|(_, (_, stamp))| *stamp)
            .map(|(k, (s, _))| (*k, *s));
        if let Some((old_key, slot)) = oldest {
            self.slots.remove(&old_key);
            slot
        } else {
            0
        }
    }
}
