//! Tick preparation admits every chunk a mod's terrain write may reach, before anything
//! mutates: in a saved world, every deferred payload liquids read near it; and a corrupt chunk
//! the liquids it may wake would read refuses the tick.
use super::former::{Former, chunk, coord};
use super::{INSIDE, other_than, tile_at};
use crate::{fixtures::app, status, ticks};
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_mod_host::runtime::SystemStatus;
use noumena_save::{SaveReader, write_save_indexed};
use noumena_sim::{ModSet, SimTickSchedule, WorldReadError, WorldSet, run_tick};
use noumena_world::{
    Chunk as Tiles, ChunkCoord, ChunkStore, MaterialRegistry, Tile, WorldGen, base_materials,
    from_save_indexed, to_save,
};

/// Deferred payloads read by the time the mods begin, and once liquids have read.
#[derive(Resource, Default)]
struct PayloadReads(Vec<usize>);

fn count_reads(world: &mut World) {
    let reads = world.resource::<ChunkStore>().payload_reads();
    world.resource_mut::<PayloadReads>().0.push(reads);
}

/// Reads every chunk within two of each awake one, as far as liquids may read after the mods.
fn liquids(world: &mut World) {
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        let generator = world.resource::<WorldGen>();
        let extent = generator.config.chunk_extent();
        for awake in store.unsettled() {
            for step in cube(IVec3::splat(-2), IVec3::splat(3)) {
                let near = awake.0 + step;
                if near.cmpge(IVec3::ZERO).all() && near.cmplt(extent).all() {
                    store.chunk(generator, ChunkCoord(near));
                }
            }
        }
    });
}

/// Every offset from `min` up to `max`, exclusive.
fn cube(min: IVec3, max: IVec3) -> Vec<IVec3> {
    let mut all = Vec::new();
    for z in min.z..max.z {
        for y in min.y..max.y {
            for x in min.x..max.x {
                all.push(IVec3::new(x, y, z));
            }
        }
    }
    all
}

#[test]
fn a_write_in_a_saved_world_wakes_only_chunks_prepared_before_the_tick() {
    let former = Former {
        at: 1,
        footprint: vec![chunk(INSIDE)],
        ..Former::default()
    };
    let mut app = app(former.clone());
    app.init_resource::<PayloadReads>().add_systems(
        SimTickSchedule,
        (
            count_reads.before(ModSet::Plants),
            (liquids, count_reads).chain().in_set(WorldSet::Liquids),
        ),
    );
    // Every chunk is saved settled, and stays deferred once loaded until a tick prepares it.
    let world = app.world();
    let (generator, materials) = (
        world.resource::<WorldGen>(),
        world.resource::<MaterialRegistry>(),
    );
    let mut store = ChunkStore::default();
    for chunk in cube(IVec3::ZERO, generator.config.chunk_extent()) {
        store.insert_loaded(ChunkCoord(chunk), Tiles::Uniform(Tile::default()));
        store.settle(ChunkCoord(chunk));
    }
    let data = to_save(generator, materials, &store, 0, 1, IVec3::ZERO).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("deferred.nsave");
    write_save_indexed(&path, &data, &[], &store.chunk_hashes()).unwrap();
    let loaded = from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials()).unwrap();
    app.insert_resource(loaded.store);
    assert!(app.world().resource::<ChunkStore>().pending_chunks() > 1);
    // The write wakes its chunk and their faces, whose liquids may read two chunks further.
    let written = other_than(Tile::default());
    *former.writes.lock().unwrap() = vec![(coord(INSIDE), written.bits())];
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert!(!app.world().contains_resource::<WorldReadError>());
    assert_eq!(tile_at(&mut app, INSIDE), written);
    // Every payload the tick read, it read before the mods began.
    let reads = &app.world().resource::<PayloadReads>().0;
    assert!(matches!(reads[..], [prepared, after] if prepared > 1 && after == prepared));
}

#[test]
fn a_corrupt_chunk_the_liquids_a_write_wakes_could_read_refuses_the_tick() {
    // Settled and out of view, two chunks east of the footprint: a write there may wake the
    // chunk between, whose liquids may read this one.
    let corrupt = ChunkCoord(ChunkCoord::of(INSIDE).0 + 2 * IVec3::X);
    for footprint in [Vec::new(), vec![chunk(INSIDE)]] {
        let declared = !footprint.is_empty();
        let former = Former {
            at: 1,
            footprint,
            ..Former::default()
        };
        let mut app = app(former.clone());
        let before = tile_at(&mut app, INSIDE);
        let write = declared.then(|| (coord(INSIDE), other_than(before).bits()));
        *former.writes.lock().unwrap() = write.into_iter().collect();
        let mut store = app.world_mut().resource_mut::<ChunkStore>();
        store.insert_loaded(corrupt, Tiles::Compressed(vec![1, 2, 3]));
        store.settle(corrupt);
        // Without the footprint nothing reaches the chunk, so nothing checks it.
        assert_eq!(run_tick(app.world_mut()), !declared, "declared: {declared}");
        let world = app.world();
        let tick = world.resource::<SimTick>().get();
        assert_eq!(tick, u64::from(!declared));
        assert_eq!(world.contains_resource::<WorldReadError>(), declared);
        let unchecked = world.resource::<ChunkStore>().unchecked_compressed();
        assert!(unchecked.contains(&corrupt));
        assert_eq!(tile_at(&mut app, INSIDE), before, "nothing written");
    }
}
