//! Resolve actual tick inputs before any simulation system can mutate the world.
use std::collections::BTreeSet;

use crate::{
    SimSpeed, ViewChunks,
    ecology::{EcologyConfig, EcologyState},
    world::modding,
};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_world::{ChunkCoord, ChunkStore, LifecyclePolicy, WorldGen, active_set};

/// A required saved payload failed validation. Recovery requires a successful world replacement.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct WorldReadError(pub String);

/// Latches the first storage error and stops pacing; restarting speed cannot clear it.
pub fn record_read_error(world: &mut World, error: impl ToString) {
    if !world.contains_resource::<WorldReadError>() {
        world.insert_resource(WorldReadError(error.to_string()));
    }
    world.insert_resource(SimSpeed::Paused);
}

fn halo(c: ChunkCoord, r: i32) -> impl Iterator<Item = ChunkCoord> {
    (-r..=r).flat_map(move |z| {
        (-r..=r).flat_map(move |y| (-r..=r).map(move |x| ChunkCoord(c.0 + IVec3::new(x, y, z))))
    })
}

/// Whether a chunk lies in a world `extent` chunks across.
fn in_extent(extent: IVec3) -> impl Fn(&ChunkCoord) -> bool {
    move |c| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all()
}

/// Possible awake coordinates *after* this tick's transfers. A changed tile is a source or its
/// lower/horizontal neighbor. The two-tile wake radius stays within one chunk of the source
/// along each axis. set_tile also wakes every face of the destination chunk, which can reach
/// one additional chunk directly outward on the five possible transfer faces.
fn possible_wakes(awake: &BTreeSet<ChunkCoord>, extent: IVec3) -> BTreeSet<ChunkCoord> {
    const DESTINATIONS: [IVec3; 5] = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::NEG_Z];
    awake
        .iter()
        .flat_map(|&c| halo(c, 1).chain(DESTINATIONS.map(|d| ChunkCoord(c.0 + 2 * d))))
        .filter(in_extent(extent))
        .collect()
}

/// The chunks a terrain write inside `footprints` may wake before liquids run: its own and their
/// faces, as `set_tile` wakes them (the world crate keeps its list of faces to itself).
fn woken_by(footprints: &BTreeSet<ChunkCoord>, extent: IVec3) -> BTreeSet<ChunkCoord> {
    const FACES: [IVec3; 6] = [
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ];
    let near = |c: &ChunkCoord| {
        FACES
            .map(|step| ChunkCoord(c.0 + step))
            .into_iter()
            .chain([*c])
    };
    footprints
        .iter()
        .flat_map(near)
        .filter(in_extent(extent))
        .collect()
}

pub(crate) fn prepare_tick(world: &mut World, next_tick: u64) -> Result<(), String> {
    if let Some(error) = world.get_resource::<WorldReadError>() {
        return Err(error.0.clone());
    }
    if !world.contains_resource::<ChunkStore>() {
        return Ok(());
    }
    let domains = crate::ecology::tiers::terrain::domains(world, next_tick)?;
    // Mods plan read-only first; their admitted footprints are required chunks too, and their
    // plan faults commit only if the whole tick is admitted.
    let mut mods = modding::plan(world, next_tick);
    let extent = world.resource::<WorldGen>().config.chunk_extent();
    let footprints = (mods.as_mut())
        .map(|pass| modding::admit(pass, extent))
        .unwrap_or_default();
    let store = world.resource::<ChunkStore>();
    if store.pending_chunks() != 0 || !store.unchecked_compressed().is_empty() {
        let ecology = domains.values().flat_map(|b| b.required_chunks());
        let required = ecology.chain(footprints.iter().copied()).collect();
        prepare_encoding(world, next_tick, required, &footprints)?;
    }
    crate::ecology::tiers::terrain::prepare(world, domains)?;
    if let Some(pass) = mods {
        modding::commit(world, pass);
    }
    Ok(())
}

/// Prepares `required` chunks, and those this tick's liquids may reach from the chunks awake now
/// or woken by mod writes inside `footprints`, before anything mutates.
fn prepare_encoding(
    world: &mut World,
    next_tick: u64,
    mut required: BTreeSet<ChunkCoord>,
    footprints: &BTreeSet<ChunkCoord>,
) -> Result<(), String> {
    if let Some(state) = world.get_resource::<EcologyState>() {
        required.extend(state.plant_required_chunks(next_tick, world.resource::<EcologyConfig>()));
    }
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let extent = generator.config.chunk_extent();
        let mut awake = store.unsettled();
        awake.extend(woken_by(footprints, extent));
        if store.pending_chunks() > 0 {
            // Established deferred admission halo. Lifecycle-only Deferred entries need metadata.
            // Each chunk once, however many awake chunks it lies near.
            let liquid: BTreeSet<_> = (awake.iter())
                .flat_map(|&c| halo(c, 2))
                .filter(in_extent(extent))
                .collect();
            store
                .prepare_chunks(liquid.into_iter().chain(required.iter().copied()))
                .map_err(|e| e.to_string())?;
        }
        if !store.unchecked_compressed().is_empty() {
            let wakes = possible_wakes(&awake, extent);
            let mut active = active_set(
                &world.resource::<ViewChunks>().0,
                &wakes,
                world.resource::<LifecyclePolicy>(),
                generator,
            );
            active.extend(required);
            store
                .validate_compressed(&active)
                .map_err(|(c, e)| format!("chunk {c:?}: {e}"))?;
        }
        Ok(())
    })
}
