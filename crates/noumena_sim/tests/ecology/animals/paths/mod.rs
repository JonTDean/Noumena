mod drops;
use super::{founders, garden, seed};
use crate::lifecycle::rules::Backend;
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_math::IVec3;
use noumena_sim::{
    ecology::{AnimalActivity, AnimalNavigation, EcologyConfig, EcologyState, RequestedView},
    run_tick, world_state_hash,
};
use noumena_world::{Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldGen};

fn tile(app: &mut App, p: IVec3, shape: Shape) {
    app.world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| {
            let grass = w
                .resource::<MaterialRegistry>()
                .index_of("noumena.base:grass")
                .unwrap();
            store.set_tile(w.resource::<WorldGen>(), p, Tile::new(grass, shape));
        });
}

fn bridge() -> (App, IVec3) {
    habitat(false)
}

fn habitat(equal_distance: bool) -> (App, IVec3) {
    let mut app = garden(EcologyConfig {
        initial_animals: 1,
        initial_plants: 2,
        plants_per_chunk: 2,
        growth_ticks: 1000.try_into().unwrap(),
        ..Default::default()
    });
    let generator = app.world().resource::<WorldGen>();
    let p = (2..28)
        .flat_map(|y| (2..26).map(move |x| (x, y)))
        .find_map(|(x, y)| {
            let z = generator.surface_level(x, y);
            [2, 4]
                .into_iter()
                .all(|dx| generator.surface_level(x + dx, y) == z)
                .then_some(IVec3::new(x, y, z))
        })
        .unwrap();
    let view = RequestedView::clipped(IVec3::ZERO, IVec3::MAX, &generator.config);
    let extent = generator.config.chunk_extent();
    let grass = app
        .world()
        .resource::<MaterialRegistry>()
        .index_of("noumena.base:grass")
        .unwrap();
    let mut store = ChunkStore::default();
    for z in 0..extent.z {
        store.insert_loaded(
            ChunkCoord(IVec3::Z * z),
            Chunk::Uniform(Tile::new(grass, Shape::Solid)),
        );
    }
    app.insert_resource(store).insert_resource(view);
    let middle = p + 2 * IVec3::X;
    let (near, start) = if equal_distance {
        (p, middle)
    } else {
        (middle, p)
    };
    let goal = p + 4 * IVec3::X;
    for q in [near, goal] {
        tile(&mut app, q, Shape::Floor);
    }
    assert_eq!(seed(&mut app, 0).unwrap(), 2);
    for q in [near, goal] {
        tile(&mut app, q, Shape::Solid);
    }
    tile(&mut app, start, Shape::RampS);
    assert_eq!(founders(&mut app, 0).unwrap().placed, 1);
    if equal_distance {
        for dx in 0..=4 {
            tile(&mut app, p + IVec3::X * dx, Shape::Floor);
        }
        return (app, start);
    }
    tile(&mut app, near, Shape::Floor);
    tile(&mut app, goal, Shape::StairsUp);
    tile(&mut app, goal + IVec3::Z, Shape::StairsDown);
    for dx in 0..=4 {
        tile(&mut app, p + IVec3::new(dx, 1, 1), Shape::Floor);
    }
    (app, p)
}

#[test]
fn equidistant_reachable_food_is_chosen_by_stable_plant_id() {
    for backend in Backend::ALL {
        let (mut app, middle) = habitat(true);
        backend.install(&mut app);
        let life = app.world().resource::<EcologyState>();
        let low = life.plants()[&1].position;
        let high = life.plants()[&2].position;
        assert_eq!(middle.distance_squared(low), 4);
        assert_eq!(middle.distance_squared(high), 4);
        let grazer = life.animals()[&3];
        assert_eq!(grazer.position, middle);
        for _ in 0..grazer.next_update {
            assert!(run_tick(app.world_mut()));
        }
        let choice = app.world().resource::<EcologyState>().animals()[&3];
        assert_eq!(choice.activity, AnimalActivity::Seeking(1));
        assert_eq!(choice.position, middle + (low - middle).signum());
    }
}

#[test]
fn targets_reachable_food_crosses_ramp_and_stairs_and_eats_after_rebuild() {
    for backend in Backend::ALL {
        traverse(backend);
    }
}
fn traverse(backend: Backend) {
    let (mut warm, p) = bridge();
    let (mut cold, _) = bridge();
    for app in [&mut warm, &mut cold] {
        backend.install(app);
    }
    let first = warm.world().resource::<EcologyState>().animals()[&3].next_update;
    let mut visited = Vec::new();
    for t in 1..=first + 24 {
        cold.insert_resource(AnimalNavigation::default());
        if backend != Backend::Legacy {
            cold.insert_resource(noumena_sim::PathCache::default());
        }
        for app in [&mut warm, &mut cold] {
            assert!(run_tick(app.world_mut()));
        }
        let state = warm.world().resource::<EcologyState>();
        let a = state.animals()[&3];
        assert!(state.nearby_animals(a.position, 0).contains(&3));
        if a.last_accounted == t {
            visited.push(a.position);
        }
        if visited.len() == 1 {
            assert_eq!(a.activity, AnimalActivity::Seeking(2));
        }
        if visited.len() == 7 {
            assert!(a.hunger < 128);
            assert!(state.plants()[&2].biomass < 16);
        }
        assert_eq!(
            world_state_hash(warm.world_mut()),
            world_state_hash(cold.world_mut())
        );
    }
    let mut expected: Vec<_> = (0..=4).map(|dx| p + IVec3::new(dx, 1, 1)).collect();
    expected.extend([p + IVec3::new(4, 0, 1), p + IVec3::X * 4]);
    assert_eq!(visited, expected);
}

#[test]
fn a_new_wall_invalidates_the_warm_route_before_the_next_step() {
    let (mut app, p) = bridge();
    let first = app.world().resource::<EcologyState>().animals()[&3].next_update;
    for _ in 0..first {
        assert!(run_tick(app.world_mut()));
    }
    assert_eq!(
        app.world().resource::<EcologyState>().animals()[&3].position,
        p + IVec3::new(0, 1, 1)
    );
    tile(&mut app, p + IVec3::new(1, 1, 1), Shape::Solid);
    for _ in 0..28 {
        assert!(run_tick(app.world_mut()));
    }
    let a = app.world().resource::<EcologyState>().animals()[&3];
    assert_eq!(a.position.x, p.x);
    assert!(a.hunger >= 128);
}
