//! A tick's systems in turn: a corrupt compressed chunk, its check deferred, that only a later
//! system declares refuses the tick before an earlier one writes; and a system's undeclared
//! access faults it alone.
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

/// A tile of the world's far corner chunk, beyond any the box's chunk may wake.
const CORNER: IVec3 = IVec3::new(96, 96, 1);

/// A search inside the corner chunk.
fn cornered() -> PathRequest {
    let bounds = Bounds {
        min: coord(CORNER),
        max: coord(CORNER + IVec3::new(4, 4, 3)),
    };
    let start = coord(CORNER);
    PathRequest {
        bounds,
        start,
        goal: start,
        ..request(MIN, MIN, 2048, 256)
    }
}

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
fn a_corrupt_chunk_only_a_later_system_declares_refuses_the_tick_before_an_earlier_one_writes() {
    // Undeclared, the corrupt chunk is not checked: the tick runs, and the sow system's search
    // there faults it.
    for declared in [true, false] {
        let declares = declared.then(|| ("t.m:sow", vec![chunk(CORNER)]));
        let walker = Walker {
            footprint: vec![chunk(MIN)],
            declares: declares.into_iter().collect(),
            ..Walker::default()
        };
        let mut app = app(walker.clone());
        let before = tile(&mut app, WALL);
        *walker.script.lock().unwrap() = Script::from([
            ((1, "t.m:far"), vec![change(before, WALL)]),
            ((1, "t.m:sow"), vec![Step::Paths(vec![cornered()])]),
        ]);
        let corrupt = ChunkCoord::of(CORNER);
        let mut store = app.world_mut().resource_mut::<ChunkStore>();
        store.insert_loaded(corrupt, Tiles::Compressed(vec![1, 2, 3]));
        store.settle(corrupt);
        let ran = run_tick(app.world_mut());
        let world = app.world();
        let tick = world.resource::<SimTick>().get();
        assert_eq!((ran, tick), (!declared, u64::from(!declared)), "{declared}");
        assert_eq!(world.contains_resource::<WorldReadError>(), declared);
        let sow = match declared {
            true => Some(SystemStatus::Enabled),
            false => disabled(FaultCode::Footprint, 1),
        };
        assert_eq!(status(&app, "t.m:sow"), sow, "{declared}");
        let far = status(&app, "t.m:far");
        assert_eq!(far, Some(SystemStatus::Enabled), "{declared}");
        assert!(walker.found.lock().unwrap().is_empty(), "no search served");
        let written = tile(&mut app, WALL) != before;
        assert_eq!(written, !declared, "far's write");
    }
}

#[test]
fn an_undeclared_write_or_search_faults_its_system_alone() {
    for search in [true, false] {
        let walker = Walker {
            footprint: vec![chunk(MIN)],
            undeclared: vec!["t.m:sow"],
            ..Walker::default()
        };
        let mut app = app(walker.clone());
        let (wall, floor) = (tile(&mut app, WALL), tile(&mut app, MIN));
        let undeclared = match search {
            true => Step::Paths(vec![eastward()]),
            false => change(floor, MIN),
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
