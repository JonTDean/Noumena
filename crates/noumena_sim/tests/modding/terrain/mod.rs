//! Mods read and write terrain through the transaction overlay, only inside the footprint each
//! system declares as it plans: reads see the batch's own writes, a committed write takes the
//! engine's own path, and anything outside the footprint, malformed or of an unknown material
//! refuses the whole batch. Tick preparation admits every chunk a mod's write may wake, and
//! animals navigate terrain as mods leave it.
mod former;
mod navigation;

use crate::{disabled, fixtures::app, status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use former::{Former, chunk, coord};
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_save::{SaveReader, write_save_indexed};
use noumena_sim::{ModSet, SimTickSchedule, WorldReadError, WorldSet};
use noumena_world::{
    Chunk as Tiles, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldGen,
    base_materials, from_save_indexed, to_save,
};

const INSIDE: IVec3 = IVec3::new(5, 6, 1);

fn tile_at(app: &mut App, position: IVec3) -> Tile {
    let world = app.world_mut();
    world.resource_scope(|world, mut store: Mut<ChunkStore>| {
        store.tile(world.resource::<WorldGen>(), position)
    })
}

/// A tile of `tile`'s material that walks differently.
fn other_than(tile: Tile) -> Tile {
    let solid = tile.traversal_shape() == Shape::Solid;
    Tile::new(
        tile.material(),
        if solid { Shape::Open } else { Shape::Solid },
    )
}

#[test]
fn mods_read_and_write_terrain_inside_their_footprint() {
    let former = Former {
        at: 1,
        footprint: vec![chunk(INSIDE)],
        reads: vec![coord(INSIDE)],
        ..Former::default()
    };
    let mut app = app(former.clone());
    let before = tile_at(&mut app, INSIDE);
    let revision = app
        .world()
        .resource::<ChunkStore>()
        .walkability_revision(INSIDE);
    let written = other_than(before);
    *former.writes.lock().unwrap() = vec![(coord(INSIDE), written.bits())];
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    let seen = former.seen.lock().unwrap().clone();
    assert_eq!(
        seen,
        [[before.bits()], [written.bits()]],
        "its own write, read back"
    );
    assert_eq!(tile_at(&mut app, INSIDE), written);
    let store = app.world().resource::<ChunkStore>();
    assert!(
        store.walkability_revision(INSIDE) > revision,
        "through the engine's path"
    );
}

#[test]
fn terrain_outside_the_footprint_malformed_or_unknown_refuses_the_batch() {
    let outside = coord(INSIDE + IVec3::new(32, 0, 0));
    let unknown_shape = 0xF << 12;
    let unknown_material = 4095;
    let cases = [
        ("read outside", FaultCode::Footprint, Some(outside), None),
        (
            "write outside",
            FaultCode::Footprint,
            None,
            Some((outside, 0)),
        ),
        (
            "malformed",
            FaultCode::Malformed,
            None,
            Some((coord(INSIDE), unknown_shape)),
        ),
        (
            "unknown",
            FaultCode::InvalidId,
            None,
            Some((coord(INSIDE), unknown_material)),
        ),
    ];
    for (case, code, read, write) in cases {
        let former = Former {
            at: 1,
            footprint: vec![chunk(INSIDE)],
            reads: read.into_iter().collect(),
            ..Former::default()
        };
        let mut app = app(former.clone());
        let before = tile_at(&mut app, INSIDE);
        let mut writes = vec![(coord(INSIDE), other_than(before).bits())];
        writes.extend(write);
        *former.writes.lock().unwrap() = writes;
        ticks(&mut app, 1);
        assert_eq!(status(&app, "t.m:far"), disabled(code, 1), "{case}");
        assert_eq!(
            tile_at(&mut app, INSIDE),
            before,
            "nothing of the batch: {case}"
        );
    }
}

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
