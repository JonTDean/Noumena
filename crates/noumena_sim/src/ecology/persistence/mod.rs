//! Conversion between the stable disk schema and the indexed live simulation.
mod config;
mod records;
mod session;
mod snapshot;
pub use session::{restore_session, snapshot_session};
pub use snapshot::snapshot;

use super::{EcologyConfig, EcologyState, Habitat, RequestedView};
use bevy_math::{IVec2, IVec3};
use noumena_save::ecology as disk;
use noumena_world::{ChunkCoord, WorldConfig, WorldGen};

fn tier(
    saved: Option<([i32; 3], [i32; 3])>,
    world: &WorldConfig,
) -> Result<RequestedView, &'static str> {
    let Some((low, high)) = saved else {
        return Ok(RequestedView::default());
    };
    let low = ChunkCoord(IVec3::from_array(low));
    let high = ChunkCoord(IVec3::from_array(high));
    if !low.0.cmpge(IVec3::ZERO).all()
        || !high.0.cmplt(world.chunk_extent()).all()
        || !low.0.cmple(high.0).all()
    {
        return Err("invalid ecology tier bounds");
    }
    Ok(RequestedView::clipped(
        low.origin(),
        ChunkCoord(high.0 + IVec3::ONE).origin(),
        world,
    ))
}

/// Validates the entire ecology in isolation and reconstructs its derived indexes.
/// Terrain edits can strand an inhabitant until a later decision, so current substrate is
/// deliberately not an admission invariant. The caller prepares due terrain on the candidate.
pub fn restore(
    data: disk::EcologyData,
    generator: &WorldGen,
    tick: u64,
) -> Result<(EcologyState, EcologyConfig, RequestedView), &'static str> {
    let world = &generator.config;
    let cfg: EcologyConfig = data.config.try_into()?;
    let view = tier(data.view, world)?;
    let habitat = data.habitat.map(|(low, high)| Habitat {
        min: IVec2::from_array(low),
        max: IVec2::from_array(high),
    });
    if let Some(b) = habitat {
        let extent = IVec2::new(world.width as i32, world.depth as i32);
        if !b.min.cmpge(IVec2::ZERO).all()
            || !b.max.cmplt(extent).all()
            || !b.min.cmple(b.max).all()
            || b.max - b.min + IVec2::ONE != extent.min(IVec2::splat(i32::from(cfg.habitat_side)))
        {
            return Err("invalid ecology habitat bounds");
        }
    } else if data.last_id != 0 || data.animals_seeded {
        return Err("unestablished ecology has issued IDs or animal founders");
    }
    if !data.animals_seeded && !data.animals.is_empty() {
        return Err("animals without founding marker");
    }
    let mut state = EcologyState {
        last_id: data.last_id,
        habitat,
        ..Default::default()
    };
    state.herd.seeded = data.animals_seeded;
    for p in data.plants {
        records::plant(&mut state, p, &cfg, generator, tick)?;
    }
    for a in data.animals {
        records::animal(&mut state, a, &cfg, generator, tick)?;
    }
    for a in state.animals().values() {
        if let super::AnimalActivity::Seeking(id) = a.activity
            && (id == 0 || id > state.last_id() || state.animals().contains_key(&id))
        {
            return Err("food target is not an issued plant ID");
        }
    }
    Ok((state, cfg, view))
}

/// Fallible, bounded terrain admission for the next ecology decision. Unrelated deferred chunks
/// remain cold. The regular tick barrier handles later dependencies and new external inputs.
pub fn prepare_resume(
    state: &EcologyState,
    cfg: &EcologyConfig,
    generator: &WorldGen,
    store: &mut noumena_world::ChunkStore,
    completed: u64,
) -> Result<(), String> {
    let Some(next) = completed.checked_add(1) else {
        return Ok(());
    };
    let domains = super::tiers::terrain::due_domains(state, generator, next)?;
    let mut chunks = state.plant_required_chunks(next, cfg);
    chunks.extend(domains.values().flat_map(|b| b.required_chunks()));
    store.prepare_chunks(chunks).map_err(|e| e.to_string())
}
