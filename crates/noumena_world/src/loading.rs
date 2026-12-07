//! Admit an indexed world after validating its saved view and awake dependencies.
use crate::save_glue::{
    LoadError, LoadedWorld, checked_coord, from_save_with_progress, header_world,
};
use crate::{ChunkCoord, MaterialDef, WorldConfig};
use bevy_math::{IVec3, Vec2};
use noumena_save::SaveReader;
use std::collections::BTreeSet;

/// Logical pixels per tile at default zoom.
pub const PIXELS_PER_TILE: f32 = 16.0;
pub const DEFAULT_ZOOM: f32 = 1.0;
pub const VIEW_LEVELS_BELOW: i32 = 4;
pub const REFERENCE_VIEWPORT: Vec2 = Vec2::new(1920.0, 1080.0);

/// Inclusive minimum and exclusive maximum tile coordinates for a logical pixel viewport.
#[must_use]
pub fn view_region(
    center: Vec2,
    zoom: f32,
    window: Vec2,
    level: i32,
    levels_below: i32,
) -> (IVec3, IVec3) {
    let half = window * (zoom / PIXELS_PER_TILE) * 0.5;
    let min = (center - half).floor().as_ivec2();
    let max = (center + half).ceil().as_ivec2();
    (
        min.extend(level.saturating_sub(levels_below).max(0)),
        max.extend(level.saturating_add(1)),
    )
}

/// The initial camera anchor for a freshly generated world.
#[must_use]
pub fn default_view_anchor(config: &WorldConfig) -> IVec3 {
    IVec3::new(
        (config.width / 2) as i32,
        (config.depth / 2) as i32 + crate::CHUNK_SIZE_XY / 2,
        config.surface_level as i32,
    )
}

/// V1 stores an anchor. Admission covers the default zoom at the reference viewport.
/// A larger or resized window can request additional chunks after replacement.
pub fn saved_view_chunks(config: &WorldConfig, view: IVec3) -> BTreeSet<ChunkCoord> {
    let extent = IVec3::new(
        config.width as i32,
        config.depth as i32,
        config.levels as i32,
    );
    let view = view.clamp(IVec3::ZERO, extent - IVec3::ONE);
    let (min, max) = view_region(
        view.truncate().as_vec2(),
        DEFAULT_ZOOM,
        REFERENCE_VIEWPORT,
        view.z,
        VIEW_LEVELS_BELOW,
    );
    let first = ChunkCoord::of(min.max(IVec3::ZERO)).0;
    let last = ChunkCoord::of(max.min(extent) - IVec3::ONE).0;
    let mut result = BTreeSet::new();
    for z in first.z..=last.z {
        for y in first.y..=last.y {
            for x in first.x..=last.x {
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
