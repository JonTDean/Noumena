//! A plant-phase terrain edit changes the same tick's animal movement.
use super::{
    former::{Former, chunk, coord},
    tile_at,
};
use crate::{
    ecology::{ecology_app, install},
    status, ticks,
};
use noumena_mod_host::runtime::SystemStatus;
use noumena_sim::ecology::EcologyState;
use noumena_world::{Shape, Tile};

#[test]
fn animals_navigate_terrain_as_mods_leave_it() {
    // Find a real grazer decision which traverses an edge in the unmodified world.
    let mut baseline = ecology_app();
    install(&mut baseline, true, None).unwrap();
    let (at, id, from) = (1..=128)
        .find_map(|t| {
            let state = baseline.world().resource::<EcologyState>();
            let due = state
                .animals()
                .iter()
                .filter(|(_, a)| a.next_update <= t)
                .map(|(&id, a)| (id, a.position))
                .collect::<Vec<_>>();
            ticks(&mut baseline, 1);
            let after = baseline.world().resource::<EcologyState>();
            due.into_iter()
                .find(|(id, p)| after.animals().get(id).is_some_and(|a| a.position != *p))
                .map(|(id, p)| (t, id, p))
        })
        .expect("a grazer walks in the control world");

    let mut app = ecology_app();
    let former = Former {
        at,
        footprint: vec![chunk(from)],
        ..Default::default()
    };
    install(&mut app, true, Some(Box::new(former.clone()))).unwrap();
    let wall = Tile::new(tile_at(&mut app, from).material(), Shape::Solid);
    *former.writes.lock().unwrap() = vec![(coord(from), wall.bits())];
    ticks(&mut app, at);
    assert_eq!(tile_at(&mut app, from), wall);
    for system in ["t.m:far", "noumena.base:animals"] {
        assert_eq!(status(&app, system), Some(SystemStatus::Enabled));
    }
    let a = app.world().resource::<EcologyState>().animals()[&id];
    assert_eq!(
        (a.last_accounted, a.position),
        (at, from),
        "the due grazer cannot exit the tile the earlier mod just blocked"
    );
}
