//! Animal navigation prepared for a tick is brought up to the terrain mods write before the
//! animals step, so animals never walk the terrain as it was before the mods ran.
use super::{
    former::{Former, chunk, coord},
    other_than, tile_at,
};
use crate::{
    ecology::{ecology_app, install},
    status, ticks,
};
use bevy_ecs::prelude::*;
use noumena_mod_host::runtime::SystemStatus;
use noumena_sim::ecology::{AnimalNavigation, EcologyState};
use noumena_sim::{ModSet, SimTickSchedule, WorldSet};
use noumena_world::{ChunkCoord, ChunkStore};

/// Whether each due animal's map was current as the animals step began, tick after tick.
#[derive(Resource, Default)]
struct Current(Vec<bool>);

fn check(world: &mut World) {
    // The tick running, as the ecology counts it: one past the last completed.
    let tick = world.resource::<noumena_core::SimTick>().get() + 1;
    let (ecology, store) = (
        world.resource::<EcologyState>(),
        world.resource::<ChunkStore>(),
    );
    let maps = world.resource::<AnimalNavigation>();
    let due = ecology.animals().values().filter(|a| a.next_update <= tick);
    let current: Vec<_> = due
        .map(|a| {
            maps.map(ChunkCoord::of(a.position))
                .expect("prepared")
                .is_current(store)
        })
        .collect();
    world.resource_mut::<Current>().0.extend(current);
}

#[test]
fn animals_navigate_terrain_as_mods_leave_it() {
    let mut app = ecology_app();
    let ecology = app.world().resource::<EcologyState>();
    let first = ecology
        .animals()
        .values()
        .min_by_key(|a| a.next_update)
        .expect("founders");
    let (at, above) = (first.next_update, first.position + bevy_math::IVec3::Z);
    let former = Former {
        at,
        footprint: vec![chunk(above)],
        ..Former::default()
    };
    install(&mut app, true, Some(Box::new(former.clone()))).expect("installed");
    let written = other_than(tile_at(&mut app, above));
    *former.writes.lock().unwrap() = vec![(coord(above), written.bits())];
    app.init_resource::<Current>().add_systems(
        SimTickSchedule,
        check.after(ModSet::Animals).before(WorldSet::Animals),
    );
    ticks(&mut app, at);
    assert_eq!(status(&app, "t.m:far"), Some(SystemStatus::Enabled));
    assert_eq!(tile_at(&mut app, above), written);
    let current = &app.world().resource::<Current>().0;
    assert!(!current.is_empty() && current.iter().all(|&c| c));
}
