//! Admit an indexed world after validating its saved view and awake dependencies.
use crate::save_glue::{
    LoadError, LoadedWorld, checked_coord, from_save_with_progress, header_world,
};
use crate::{ChunkCoord, MaterialDef, WorldConfig};
use bevy_math::IVec3;
use noumena_save::SaveReader;
use std::collections::BTreeSet;

/// The default saved view: four chunk columns, three rows and the saved level plus four below.
/// The header stores a tile, so zoom is restored to the client's default.
pub fn saved_view_chunks(config: &WorldConfig, view: IVec3) -> BTreeSet<ChunkCoord> {
    let extent = config.chunk_extent();
    let max_tile = IVec3::new(
        config.width as i32 - 1,
        config.depth as i32 - 1,
        config.levels as i32 - 1,
    );
    let view = view.clamp(IVec3::ZERO, max_tile);
    let center = ChunkCoord::of(view).0;
    let mut result = BTreeSet::new();
    for z in (view.z - 4).max(0) / 16..=center.z {
        for y in (center.y - 1).max(0)..(center.y + 2).min(extent.y) {
            for x in (center.x - 2).max(0)..(center.x + 2).min(extent.x) {
                result.insert(ChunkCoord(IVec3::new(x, y, z)));
            }
        }
    }
    result
}

/// Old saves load eagerly; indexed saves retain ownership of their file for cold reads.
/// A later payload error is returned by ChunkStore::prepare_chunks, not hidden by this admission.
pub fn from_save_indexed(
    reader: SaveReader,
    defs: &[MaterialDef],
) -> Result<LoadedWorld, LoadError> {
    from_save_indexed_with_progress(reader, defs, |_, _| {})
}

/// Progress counts payloads actually checked, not the number of coordinates indexed.
pub fn from_save_indexed_with_progress(
    mut reader: SaveReader,
    defs: &[MaterialDef],
    mut progress: impl FnMut(u32, u32),
) -> Result<LoadedWorld, LoadError> {
    let Some(hashes) = reader.chunk_hashes().map(<[_]>::to_vec) else {
        let mut loaded = from_save_with_progress(&mut reader, defs, progress)?;
        loaded.store.attach_reader(reader);
        return Ok(loaded);
    };
    let header = reader.header().clone();
    let mut loaded = header_world(&header, defs)?;
    // Validate every coordinate before constructing the pending store; no tile multiplication
    // is performed on untrusted, out-of-range chunk coordinates.
    for (coord, _) in &hashes {
        checked_coord(&loaded.world_gen, *coord)?;
    }
    let awake = header
        .awake
        .iter()
        .map(|coord| checked_coord(&loaded.world_gen, *coord))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let total = hashes.len() as u32;
    loaded.store.attach_reader(reader);
    for (coord, hash) in hashes {
        loaded.store.insert_deferred(
            ChunkCoord(IVec3::from_array(coord)),
            hash,
            header.materials.len(),
        );
    }
    let mut required = saved_view_chunks(&loaded.world_gen.config, loaded.view);
    required.extend(&awake);
    progress(0, total);
    for coord in required {
        let before = loaded.store.payload_reads();
        loaded
            .store
            .prepare_chunks([coord])
            .map_err(|error| LoadError::Chunk {
                coord: coord.0.to_array(),
                error,
            })?;
        let count = loaded.store.payload_reads();
        if count != before {
            progress(count as u32, total);
        }
    }
    for coord in awake {
        loaded.store.wake(&loaded.world_gen, coord);
    }
    Ok(loaded)
}
