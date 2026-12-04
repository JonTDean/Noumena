//! Mods read and write terrain through the transaction overlay, only inside the footprint each
//! system declares as it plans: reads see the batch's own writes, a committed write takes the
//! engine's own path, and anything outside the footprint, malformed or of an unknown material
//! refuses the whole batch. Tick preparation admits every chunk a mod's write may wake, and
//! animals navigate terrain as mods leave it.
mod former;
mod navigation;
mod prepared;

use crate::fixtures::{app, try_install};
use crate::{disabled, status, ticks};
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use former::{Former, chunk, coord};
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::FaultCode;
use noumena_world::{
    ChunkStore, FLAG_REVEALED, LiquidKind, MaterialIndex, MaterialRegistry, Shape, Tile, WorldGen,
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
fn terrain_is_unavailable_as_a_package_initializes() {
    // No chunk is prepared before a tick, so a read there is unavailable, a fault the rule may
    // take in its stride: its systems run on.
    let former = Former {
        at: 1,
        footprint: vec![chunk(INSIDE)],
        reads: vec![coord(INSIDE)],
        ..Former::default()
    };
    let mut app = app(former.clone());
    let read = former.initialized.lock().unwrap().clone();
    assert_eq!(read, [Some(FaultCode::Unavailable)]);
    ticks(&mut app, 1);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
}

#[test]
fn a_terrain_write_as_a_package_initializes_is_unavailable_and_faults_the_package() {
    // Unlike a read, a refused write latches, as every refused batch does.
    let mut app = app(Former::default());
    let former = Former {
        reads: vec![coord(INSIDE)],
        initialize_writes: true,
        ..Former::default()
    };
    let written = other_than(tile_at(&mut app, INSIDE));
    *former.writes.lock().unwrap() = vec![(coord(INSIDE), written.bits())];
    let faults = try_install(&mut app, former.clone());
    let answers = former.initialized.lock().unwrap().clone();
    assert_eq!(answers, [Some(FaultCode::Unavailable); 2]);
    assert!(
        matches!(faults[..], [(FaultCode::Unavailable, _)]),
        "{faults:?}"
    );
    assert_eq!(status(&app, "t.m:far"), disabled(FaultCode::Unavailable, 0));
}

#[test]
fn terrain_outside_the_footprint_malformed_or_unknown_refuses_the_batch() {
    let outside = coord(INSIDE + IVec3::new(32, 0, 0));
    let mut world = app(Former::default());
    let materials = world.world().resource::<MaterialRegistry>().ids().len() as u16;
    let open = Tile::new(tile_at(&mut world, INSIDE).material(), Shape::Open);
    let liquid = |kind, depth| open.with_liquid(kind, depth).bits();
    let inside = |bits| Some((coord(INSIDE), bits));
    let (malformed, unknown) = (FaultCode::Malformed, FaultCode::InvalidId);
    let (none, water, magma) = (LiquidKind::None, LiquidKind::Water, LiquidKind::Magma);
    let cases = [
        ("read outside", FaultCode::Footprint, Some(outside), None),
        (
            "write outside",
            FaultCode::Footprint,
            None,
            Some((outside, 0)),
        ),
        ("unknown shape", malformed, None, inside(0xF << 12)),
        // The fourth kind, its bits those of water and magma together.
        (
            "unknown liquid",
            malformed,
            None,
            inside(liquid(water, 1) | liquid(magma, 1)),
        ),
        (
            "depth without liquid",
            malformed,
            None,
            inside(liquid(none, 3)),
        ),
        (
            "water without depth",
            malformed,
            None,
            inside(liquid(water, 0)),
        ),
        ("magma", malformed, None, inside(liquid(magma, 2))),
        (
            "flags",
            malformed,
            None,
            inside(open.with_flags(FLAG_REVEALED).bits()),
        ),
        (
            "unknown material",
            unknown,
            None,
            inside(Tile::new(MaterialIndex(materials), Shape::Open).bits()),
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
