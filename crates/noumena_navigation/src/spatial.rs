use std::collections::{BTreeMap, BTreeSet};

use bevy_math::IVec3;
use noumena_world::ChunkCoord;

/// One bucket membership per stable object ID. Query order is independent of insertion history.
#[derive(Debug)]
pub struct SpatialIndex<Id> {
    positions: BTreeMap<Id, IVec3>,
    buckets: BTreeMap<ChunkCoord, BTreeSet<Id>>,
}

impl<Id> Default for SpatialIndex<Id> {
    fn default() -> Self {
        Self {
            positions: BTreeMap::new(),
            buckets: BTreeMap::new(),
        }
    }
}

impl<Id: Copy + Ord> SpatialIndex<Id> {
    /// An existing ID is moved.
    pub fn insert(&mut self, id: Id, position: IVec3) {
        let bucket = ChunkCoord::of(position);
        if let Some(previous) = self.positions.insert(id, position) {
            let old = ChunkCoord::of(previous);
            if old == bucket {
                return;
            }
            self.unbucket(id, old);
        }
        self.buckets.entry(bucket).or_default().insert(id);
    }

    pub fn move_to(&mut self, id: Id, position: IVec3) -> bool {
        if !self.positions.contains_key(&id) {
            return false;
        }
        self.insert(id, position);
        true
    }

    pub fn remove(&mut self, id: Id) -> bool {
        let Some(previous) = self.positions.remove(&id) else {
            return false;
        };
        self.unbucket(id, ChunkCoord::of(previous));
        true
    }

    fn unbucket(&mut self, id: Id, bucket: ChunkCoord) {
        let members = self
            .buckets
            .get_mut(&bucket)
            .expect("indexed ID has a bucket");
        members.remove(&id);
        if members.is_empty() {
            self.buckets.remove(&bucket);
        }
    }

    /// The occupied buckets by chunk, each with its IDs in stable order.
    pub fn buckets(&self) -> &BTreeMap<ChunkCoord, BTreeSet<Id>> {
        &self.buckets
    }

    /// Stable ID order within a single chunk, including co-located objects.
    pub fn in_chunk(&self, coord: ChunkCoord) -> impl Iterator<Item = Id> + '_ {
        self.buckets.get(&coord).into_iter().flatten().copied()
    }

    /// All IDs inside the closed 3D sphere. For large radii scan occupied buckets only.
    pub fn near(&self, position: IVec3, radius: u32) -> Vec<Id> {
        let bound = |delta: i64| {
            ChunkCoord::of(IVec3::from_array(position.to_array().map(|n| {
                (i64::from(n) + delta).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            })))
            .0
        };
        let lo = bound(-i64::from(radius));
        let hi = bound(i64::from(radius));
        let count: u128 = (hi - lo + IVec3::ONE)
            .to_array()
            .map(|n| n as u128)
            .iter()
            .product();
        let mut matches = Vec::new();
        let mut visit = |ids: &BTreeSet<Id>| {
            for id in ids {
                let distance: i128 = self.positions[id]
                    .to_array()
                    .into_iter()
                    .zip(position.to_array())
                    .map(|(a, b)| (i128::from(a) - i128::from(b)).pow(2))
                    .sum();
                if distance <= i128::from(radius).pow(2) {
                    matches.push(*id);
                }
            }
        };
        if count <= self.buckets.len() as u128 {
            for z in lo.z..=hi.z {
                for y in lo.y..=hi.y {
                    for x in lo.x..=hi.x {
                        if let Some(ids) = self.buckets.get(&ChunkCoord(IVec3::new(x, y, z))) {
                            visit(ids);
                        }
                    }
                }
            }
        } else {
            for (coord, ids) in &self.buckets {
                if coord.0.cmpge(lo).all() && coord.0.cmple(hi).all() {
                    visit(ids);
                }
            }
        }
        matches.sort_unstable();
        matches
    }
}
