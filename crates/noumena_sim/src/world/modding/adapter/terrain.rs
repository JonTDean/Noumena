//! Terrain through the transaction overlay, inside each system's admitted footprint. Reads see
//! the batch's latest staged tile over the committed one. Writes are checked as they are
//! submitted, and applied at commit through the store's own revision, dirty and wake-up marks;
//! tick preparation admitted every chunk those marks reach.
use super::EngineAdapter;
use bevy_math::IVec3;
use noumena_mod_sdk::{Coord, FaultCode, HostError, HostResult};
use noumena_world::{ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Tile, WorldGen};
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
    /// Each tile at `positions`, as the open batch leaves it; all inside the open invocation's
    /// footprint, checked before any is read.
    pub(super) fn read_terrain(&self, positions: &[Coord]) -> HostResult<Vec<u32>> {
        let txn = self.open()?;
        let (Some(store), Some(footprints)) = (&self.terrain, &self.grant.footprints) else {
            return Self::unavailable("terrain");
        };
        let invocation = self.invocation.as_ref();
        let footprint = invocation.and_then(|(_, system)| footprints.get(system));
        for &position in positions {
            inside(footprint, position)?;
        }
        let mut store = store.borrow_mut();
        let read = |&position: &Coord| {
            let committed = || store.tile(&self.generator, ivec(position)).bits();
            txn.terrain_at(position).unwrap_or_else(committed)
        };
        Ok(positions.iter().map(read).collect())
    }
}

/// Why the liquids could not hold `tile`, if they could not. They add to a tile's depth and
/// make it water, so a depth without water would grow from nothing; water without depth, magma
/// and the flags are not this version's to write.
fn unheld(tile: Tile) -> Option<&'static str> {
    match (tile.liquid_kind(), tile.liquid_depth()) {
        _ if tile.flags() != 0 => Some("reserved tile flags"),
        (LiquidKind::None, 1..) => Some("a liquid depth without a liquid"),
        (LiquidKind::Water, 0) => Some("water without depth"),
        (LiquidKind::Magma, _) => Some("reserved magma"),
        _ => None,
    }
}

/// Checks a terrain write as it is submitted: inside `footprint`, as tile bits this version
/// reads and the liquids can hold, of a material `materials` holds.
pub(super) fn admit(
    footprint: Option<&BTreeSet<ChunkCoord>>,
    materials: &MaterialRegistry,
    position: Coord,
    bits: u32,
) -> HostResult<()> {
    inside(footprint, position)?;
    let malformed = |reason: String| HostError::new(FaultCode::Malformed, reason);
    let tile = Tile::from_bits(bits).map_err(|error| malformed(error.to_string()))?;
    if let Some(reason) = unheld(tile) {
        return Err(malformed(reason.to_owned()));
    }
    match materials.holds(tile.material()) {
        true => Ok(()),
        false => Err(HostError::new(FaultCode::InvalidId, "unknown material")),
    }
}

/// Applies committed terrain `edits` in order. Each may decompress its chunk and generate its
/// neighbours, memory not yet reserved before commit: host memory accounting is to come.
pub(super) fn apply(store: &mut ChunkStore, generator: &WorldGen, edits: &[(Coord, u32)]) {
    for &(position, bits) in edits {
        let tile = Tile::from_bits(bits).expect("admitted as it was submitted");
        store.set_tile(generator, ivec(position), tile);
    }
}
