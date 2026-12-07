use super::{founders, garden, seed, tile};
use crate::lifecycle::rules::Backend;
use bevy_app::App;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_sim::{
    ecology::{Animal, AnimalActivity, EcologyConfig, EcologyState, RequestedView},
    run_tick,
};
use noumena_world::{Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldGen};

fn next_decision(app: &mut App) -> Animal {
    let t = app.world().resource::<SimTick>().get();
    let due = app.world().resource::<EcologyState>().animals()[&2].next_update;
    for _ in t..due {
        assert!(run_tick(app.world_mut()));
    }
    app.world().resource::<EcologyState>().animals()[&2]
}

#[test]
fn hungry_grazer_seeks_and_eats_across_two_drops_below_a_chunk_boundary() {
    for backend in Backend::ALL {
        two_drops(backend);
    }
}
fn two_drops(backend: Backend) {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        plants_per_chunk: 1,
        initial_animals: 1,
        growth_ticks: 1000.try_into().unwrap(),
        ..Default::default()
    });
    let base = IVec3::new(2, 2, 27);
    let food = base + IVec3::X * 2;
    let lip = base + IVec3::Z * 5;
    let landing = lip + IVec3::new(1, 0, -3);
    let generator = app.world().resource::<WorldGen>();
    for p in [base, food] {
        assert_eq!(generator.surface_level(p.x, p.y), p.z);
    }
    let view = RequestedView::clipped(IVec3::ZERO, IVec3::MAX, &generator.config);
    let grass = app
        .world()
        .resource::<MaterialRegistry>()
        .index_of("noumena.base:grass")
        .unwrap();
    let mut store = ChunkStore::default();
    for p in [base, lip] {
        store.insert_loaded(
            ChunkCoord::of(p),
            Chunk::Uniform(Tile::new(grass, Shape::Solid)),
        );
    }
    app.insert_resource(store).insert_resource(view);
    tile(&mut app, food, Shape::Floor);
    assert_eq!(seed(&mut app, 0).unwrap(), 1);
    tile(&mut app, food, Shape::Solid);
    tile(&mut app, base, Shape::Floor);
    assert_eq!(founders(&mut app, 0).unwrap().placed, 1);
    tile(&mut app, food, Shape::Floor);

    backend.install(&mut app);

    // Raise the animal from its real founding surface to the lip, one legal stair edge per turn.
    for z in base.z..lip.z {
        let here = IVec3::new(base.x, base.y, z);
        tile(&mut app, here, Shape::StairsUp);
        tile(&mut app, here + IVec3::Z, Shape::StairsDown);
        assert_eq!(next_decision(&mut app).position, here + IVec3::Z);
        tile(&mut app, here, Shape::Solid);
    }
    tile(&mut app, lip, Shape::Floor);
    tile(&mut app, lip + IVec3::Y, Shape::Floor); // A legal wandering step away from the plant.
    tile(&mut app, landing, Shape::Floor);
    for z in landing.z + 1..=lip.z {
        tile(&mut app, IVec3::new(landing.x, landing.y, z), Shape::Open);
    }
    for z in food.z + 1..=landing.z {
        tile(&mut app, IVec3::new(food.x, food.y, z), Shape::Open);
    }
    let state = app.world().resource::<EcologyState>();
    assert_eq!(state.nearby_edible(lip, 8), [1]);
    let biomass = state.plants()[&1].biomass;
    let first = next_decision(&mut app);
    assert_eq!(first.activity, AnimalActivity::Seeking(1));
    assert_eq!(first.position, landing);
    let second = next_decision(&mut app);
    assert_eq!(second.position, food);
    assert!(second.hunger < 128);
    assert!(app.world().resource::<EcologyState>().plants()[&1].biomass < biomass);
}
