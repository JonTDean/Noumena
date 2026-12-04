//! A tick's systems in turn: a corrupt deferred chunk a later system declares refuses the tick
//! before an earlier one writes, and a system's undeclared access faults it alone.
use super::walker::{Script, Step, Walker};
use super::{MAX, MIN, WALL, chunk, coord, request, tile, writes};
use crate::fixtures::app;
use crate::{disabled, status};
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_mod_host::runtime::SystemStatus;
use noumena_mod_sdk::{Bounds, FaultCode, PathRequest};
use noumena_sim::{WorldReadError, run_tick};
use noumena_world::{Chunk as Tiles, ChunkCoord, ChunkStore, Shape, Tile};

/// The chunk east of the box's.
const EAST_CHUNK: IVec3 = IVec3::new(32, 0, 0);

/// A search from the box's west end into the chunk east of it.
fn eastward() -> PathRequest {
    let bounds = Bounds {
        min: coord(MIN),
        max: coord(MAX + EAST_CHUNK),
    };
    PathRequest {
        bounds,
        ..request(MIN, MIN, 2048, 256)
    }
}

/// A write of `tile`'s material at `position`, changing its walkability.
fn change(tile: Tile, position: IVec3) -> Step {
    let shape = match tile.shape() {
        Shape::Solid => Shape::Floor,
        _ => Shape::Solid,
    };
    writes(tile.material(), shape, &[position])
}

#[test]
fn a_corrupt_chunk_a_later_system_declares_refuses_the_tick_before_an_earlier_one_writes() {
    let walker = Walker {
        footprint: vec![chunk(MIN), chunk(MIN + EAST_CHUNK)],
        ..Walker::default()
    };
    let mut app = app(walker.clone());
    let before = tile(&mut app, WALL);
    *walker.script.lock().unwrap() = Script::from([
        ((1, "t.m:far"), vec![change(before, WALL)]),
        ((1, "t.m:sow"), vec![Step::Paths(vec![eastward()])]),
    ]);
    let corrupt = ChunkCoord::of(MIN + EAST_CHUNK);
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    store.insert_loaded(corrupt, Tiles::Compressed(vec![1, 2, 3]));
    store.settle(corrupt);
    assert!(!run_tick(app.world_mut()), "the tick is refused");
    let world = app.world();
    assert_eq!(world.resource::<SimTick>().get(), 0);
    assert!(world.contains_resource::<WorldReadError>());
    for system in ["t.m:far", "t.m:sow"] {
        assert_eq!(
            status(&app, system),
            Some(SystemStatus::Enabled),
            "{system}"
        );
    }
    assert!(walker.found.lock().unwrap().is_empty(), "no system ran");
    assert_eq!(tile(&mut app, WALL), before, "nothing written");
}

#[test]
fn an_undeclared_write_or_search_faults_its_system_alone() {
    for undeclared in [Step::Paths(vec![eastward()]), Step::Write(Vec::new())] {
        let walker = Walker {
            footprint: vec![chunk(MIN)],
            undeclared: vec!["t.m:sow"],
            ..Walker::default()
        };
        let mut app = app(walker.clone());
        let (wall, floor) = (tile(&mut app, WALL), tile(&mut app, MIN));
        let undeclared = match undeclared {
            Step::Write(_) => change(floor, MIN),
            search => search,
        };
        *walker.script.lock().unwrap() = Script::from([
            ((1, "t.m:far"), vec![change(wall, WALL)]),
            ((1, "t.m:sow"), vec![undeclared.clone()]),
        ]);
        assert!(run_tick(app.world_mut()));
        assert_eq!(app.world().resource::<SimTick>().get(), 1);
        let case = format!("{undeclared:?}");
        assert_eq!(
            status(&app, "t.m:sow"),
            disabled(FaultCode::Footprint, 1),
            "{case}"
        );
        assert_eq!(
            status(&app, "t.m:far"),
            Some(SystemStatus::Enabled),
            "{case}"
        );
        assert_ne!(tile(&mut app, WALL), wall, "{case}: far's write");
        assert_eq!(tile(&mut app, MIN), floor, "{case}: sow's write refused");
        assert!(walker.found.lock().unwrap().is_empty(), "{case}");
    }
}
