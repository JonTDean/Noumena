//! Terrain through the transaction overlay, inside each system's admitted footprint. Reads see
//! the batch's latest staged tile over the committed one.
use super::EngineAdapter;
use bevy_math::IVec3;
use noumena_mod_sdk::{Coord, FaultCode, HostError, HostResult};
use noumena_world::ChunkCoord;
use std::collections::{BTreeMap, BTreeSet};

/// Each admitted system's terrain footprint, by system.
pub type Footprints = BTreeMap<String, BTreeSet<ChunkCoord>>;

fn ivec(position: Coord) -> IVec3 {
    IVec3::new(position.x, position.y, position.z)
}

/// Refuses `position` unless its chunk is in `footprint`.
fn inside(footprint: Option<&BTreeSet<ChunkCoord>>, position: Coord) -> HostResult<()> {
    let chunk = ChunkCoord::of(ivec(position));
    match footprint.is_some_and(|chunks| chunks.contains(&chunk)) {
        true => Ok(()),
        false => Err(HostError::new(
            FaultCode::Footprint,
            "terrain outside the footprint",
        )),
    }
}

impl EngineAdapter {
    /// The open invocation's footprint, if its system declared one.
    pub(super) fn footprint(&self) -> Option<&BTreeSet<ChunkCoord>> {
        let (_, system) = self.invocation.as_ref()?;
        self.footprints.get(system)
    }

    /// Each tile at `positions`, as the open batch leaves it.
    pub(super) fn read_terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        let txn = self.open()?;
        let Some(store) = &self.terrain else {
            return Self::unavailable("terrain");
        };
        let mut store = store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let footprint = self.footprint();
        let read = |&position: &Coord| {
            inside(footprint, position)?;
            let committed = || store.tile(&self.generator, ivec(position)).bits();
            Ok(txn.terrain_at(position).unwrap_or_else(committed))
        };
        positions.iter().map(read).collect()
    }
}
