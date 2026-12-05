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
pub(in crate::world) fn in_extent(extent: IVec3) -> impl Fn(&ChunkCoord) -> bool {
    move |c| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all()
}

/// Every chunk inside a world `extent` chunks across and within the cube of side `2r + 1`
/// around one of `chunks`. Grown one axis at a time, a chunk of the result is reached at most
/// `2r + 1` times an axis, not once for each chunk whose cube holds it.
fn grown(chunks: &BTreeSet<ChunkCoord>, r: i32, extent: IVec3) -> BTreeSet<ChunkCoord> {
    let mut grown = chunks.clone();
    for axis in [IVec3::X, IVec3::Y, IVec3::Z] {
        let along = |&ChunkCoord(c): &ChunkCoord| (-r..=r).map(move |d| ChunkCoord(c + axis * d));
        grown = grown.iter().flat_map(along).collect();
    }
    grown.retain(in_extent(extent));
    grown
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
    modding::session::ensure_base(world)?;
    let domains = if world.contains_resource::<crate::ModRuntime>() {
        Default::default()
    } else {
        crate::ecology::tiers::terrain::domains(world, next_tick)?
    };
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
    if !world.contains_resource::<crate::ModRuntime>()
        && let Some(state) = world.get_resource::<EcologyState>()
    {
        required.extend(state.plant_required_chunks(next_tick, world.resource::<EcologyConfig>()));
    }
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let extent = generator.config.chunk_extent();
        let mut awake = store.unsettled();
        awake.extend(woken_by(footprints, extent));
        if store.pending_chunks() > 0 {
            // Established deferred admission halo. Lifecycle-only Deferred entries need metadata.
            let liquid = grown(&awake, 2, extent);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growing_an_axis_at_a_time_reaches_the_cube_around_each_chunk_inside_the_world() {
        let extent = IVec3::new(7, 6, 4);
        let at = |x, y, z| ChunkCoord(IVec3::new(x, y, z));
        // Corners, a pair of neighbours whose cubes overlap, and one in the middle of the world.
        let chunks = BTreeSet::from([
            at(0, 0, 0),
            at(6, 5, 3),
            at(2, 2, 1),
            at(3, 2, 1),
            at(4, 3, 2),
        ]);
        let cubes = chunks.iter().flat_map(|&c| halo(c, 2));
        let cubes: BTreeSet<_> = cubes.filter(in_extent(extent)).collect();
        assert_eq!(grown(&chunks, 2, extent), cubes);
        assert_eq!(grown(&BTreeSet::new(), 2, extent), BTreeSet::new());
    }
}
