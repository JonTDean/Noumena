//! Chunk lifecycle: which chunks are active, and what happens to the rest. Active chunks stay
//! readable; inactive modified chunks are compressed, and inactive pristine chunks dropped, only after
//! a delay, so chunks near the active boundary never flip between forms.

use std::collections::BTreeSet;

use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;

use super::Chunk;
use super::store::{ChunkStore, FACES};
use crate::config::ChunkCoord;
use crate::tile::Tile;
use crate::worldgen::WorldGen;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifecyclePolicy {
    /// Chunks around the view, on x and y, that are active too.
    pub margin: i32,
    /// Ticks a chunk must stay inactive before it is compressed or dropped.
    pub compress_after_ticks: u64,
}

impl Default for LifecyclePolicy {
    fn default() -> Self {
        Self {
            margin: 1,
            compress_after_ticks: 600,
        }
    }
}

/// The chunks to simulate: the view plus `margin` on x and y, and every unsettled chunk with its six
/// neighbours, clipped to the world. What is on screen doesn't decide what is simulated.
#[must_use]
pub fn active_set(
    view_chunks: &BTreeSet<ChunkCoord>,
    unsettled: &BTreeSet<ChunkCoord>,
    policy: &LifecyclePolicy,
    world_gen: &WorldGen,
) -> BTreeSet<ChunkCoord> {
    let extent = world_gen.config.chunk_extent();
    let inside = |c: IVec3| c.cmpge(IVec3::ZERO).all() && c.cmplt(extent).all();
    let m = policy.margin;
    let around_view = view_chunks.iter().flat_map(|v| {
        (-m..=m).flat_map(move |dy| (-m..=m).map(move |dx| v.0 + IVec3::new(dx, dy, 0)))
    });
    let around_unsettled = unsettled
        .iter()
        .flat_map(|u| std::iter::once(u.0).chain(FACES.iter().map(move |step| u.0 + *step)));
    around_view
        .chain(around_unsettled)
        .filter(|c| inside(*c))
        .map(ChunkCoord)
        .collect()
}

impl ChunkStore {
    /// A chunk's tiles for reading, generated if absent and decompressed if compressed. Unlike
    /// [`ChunkStore::entry`] this keeps the cached hash, so it is for reads only.
    pub fn chunk(&mut self, world_gen: &WorldGen, coord: ChunkCoord) -> &Chunk {
        &self.readable(world_gen, coord).chunk
    }

    /// Marks a chunk's liquids as possibly moving, generating the chunk if absent. Ignores chunks
    /// outside the world.
    pub fn wake(&mut self, world_gen: &WorldGen, coord: ChunkCoord) {
        if world_gen.in_world(coord.origin()) {
            self.metadata(world_gen, coord).settled = false;
        }
    }

    /// Marks a held chunk's liquids as at rest.
    pub fn settle(&mut self, coord: ChunkCoord) {
        if let Some(entry) = self.entries.get_mut(&coord) {
            entry.settled = true;
        }
    }

    /// Chunks whose liquids may still move.
    #[must_use]
    pub fn unsettled(&self) -> BTreeSet<ChunkCoord> {
        self.entries
            .iter()
            .filter(|(_, e)| !e.settled)
            .map(|(c, _)| *c)
            .collect()
    }

    /// Runs one lifecycle pass at `tick`.
    pub fn update_lifecycle(
        &mut self,
        world_gen: &WorldGen,
        active: &BTreeSet<ChunkCoord>,
        tick: u64,
        policy: &LifecyclePolicy,
    ) {
        self.tick = tick;
        for coord in active {
            if world_gen.in_world(coord.origin()) {
                if self.is_deferred(*coord) {
                    self.metadata(world_gen, *coord).last_active = tick;
                } else {
                    self.readable(world_gen, *coord).last_active = tick;
                }
            }
        }
        let delay = policy.compress_after_ticks;
        let cold = |last_active: u64| tick.saturating_sub(last_active) >= delay;
        self.entries.retain(|coord, entry| {
            let keep = entry.modified || !cold(entry.last_active);
            if !keep {
                self.revisions.forget(*coord);
            }
            keep
        });
        for (coord, entry) in &mut self.entries {
            if std::mem::take(&mut entry.unscanned) {
                let chunk = std::mem::replace(&mut entry.chunk, Chunk::Uniform(Tile::default()));
                entry.chunk = chunk.normalized();
            }
            let dense = matches!(entry.chunk, Chunk::Dense(_));
            if dense && !active.contains(coord) && cold(entry.last_active) {
                entry.chunk = entry
                    .chunk
                    .compressed()
                    .expect("dense chunks always encode");
            }
        }
    }
}
