use super::*;
use bevy_ecs::prelude::Mut;
use noumena_core::SimTick;
use noumena_save::ecology::{Activity, Animal, Config, EcologyData, Plant};
use noumena_sim::ecology::{AnimalActivity, persistence::restore};
use noumena_sim::{run_tick, world_state_hash};
use noumena_world::{Chunk, ChunkCoord, ChunkStore, MaterialRegistry, Shape, Tile, WorldGen};

pub(super) const FOOD: IVec3 = IVec3::new(203, 201, 5);

pub(super) fn scenario() -> Server {
    let mut server = Server::new(&config());
    let plant = Plant {
        id: 1,
        species: 0,
        position: FOOD.to_array(),
        age_ticks: 71,
        biomass: 6,
        growth_remainder: 0,
        last_accounted: 10,
        next_update: 11,
    };
    let grazer = Animal {
        id: 4,
        species: 0,
        position: (FOOD - 2 * IVec3::X).to_array(),
        hunger: 125,
        fatigue: 0,
        age_ticks: 600,
        reproduce_after: 8,
        last_accounted: 7,
        next_update: 11,
        activity: Activity::Wandering,
    };
    let data = EcologyData {
        config: Config {
            habitat_side: 8,
            plant_interval: 1,
            growth_ticks: 128,
            ..Default::default()
        },
        habitat: Some(([198, 198], [205, 205])),
        last_id: 6,
        animals_seeded: true,
        plants: vec![
            plant.clone(),
            Plant {
                id: 2,
                age_ticks: 6139,
                biomass: 0,
                position: (FOOD + IVec3::Y).to_array(),
                ..plant.clone()
            },
            Plant {
                id: 3,
                age_ticks: 6142,
                position: (FOOD + 2 * IVec3::Y).to_array(),
                ..plant
            },
        ],
        animals: vec![
            grazer.clone(),
            Animal {
                id: 5,
                ..grazer.clone()
            },
            Animal {
                id: 6,
                age_ticks: 4600,
                hunger: 128,
                position: (FOOD - 2 * IVec3::X + 2 * IVec3::Y).to_array(),
                activity: Activity::Seeking(3),
                ..grazer
            },
        ],
        view: None,
    };
    let world = server.app.world_mut();
    let (state, cfg, tier) = restore(data, world.resource::<WorldGen>(), 10).unwrap();
    world.insert_resource(state);
    world.insert_resource(cfg);
    world.insert_resource(tier);
    world.insert_resource(SimTick(10));
    world.resource_scope(|w, mut store: Mut<ChunkStore>| {
        let registry = w.resource::<MaterialRegistry>();
        let floor = Tile::new(
            registry.index_of("noumena.base:grass").unwrap(),
            Shape::Floor,
        );
        store.insert_loaded(ChunkCoord::of(FOOD), Chunk::Uniform(floor));
        store.settle(ChunkCoord::of(FOOD));
    });
    server.send(ClientMessage::ViewRegion {
        min: FOOD,
        max: FOOD + IVec3::ONE,
    });
    server
}

#[test]
fn per_tick_resume_rebuilds_route_before_contested_feeding_birth_death_and_demotion() {
    let mut original = scenario();
    for _ in 11..=14 {
        assert!(run_tick(original.app.world_mut()));
    }
    let state = original.app.world().resource::<EcologyState>();
    for &id in &[4, 5] {
        assert_eq!(state.animals()[&id].activity, AnimalActivity::Seeking(1));
        assert_eq!(state.animals()[&id].position, FOOD - IVec3::X);
        assert_eq!(
            (
                state.animals()[&id].last_accounted,
                state.animals()[&id].next_update
            ),
            (11, 15)
        );
    }
    assert!(!state.plants().contains_key(&3));
    assert_eq!(
        (
            state.animals()[&6].last_accounted,
            state.animals()[&6].next_update
        ),
        (11, 15)
    );
    assert_eq!(state.animals()[&6].activity, AnimalActivity::Seeking(3)); // historical, absent plant
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pre-feeding");
    save_world(original.app.world_mut(), &path, IVec3::ZERO).unwrap();
    let mut resumed = Server::new(&config());
    load_world(resumed.app.world_mut(), &path).unwrap();
    assert_eq!(
        world_state_hash(resumed.app.world_mut()),
        world_state_hash(original.app.world_mut())
    );
    for t in 15..=85 {
        if t == 16 {
            for server in [&mut original, &mut resumed] {
                server.send(ClientMessage::ViewRegion {
                    min: IVec3::ZERO,
                    max: IVec3::ZERO,
                });
            }
        }
        for server in [&mut original, &mut resumed] {
            assert!(run_tick(server.app.world_mut()));
            let state = server.app.world().resource::<EcologyState>();
            if t == 15 {
                assert_eq!(state.plants()[&1].biomass, 0);
                assert!(!state.plants().contains_key(&2));
                assert!(!state.animals().contains_key(&6));
                assert_eq!(state.animals()[&4].hunger, 128); // first meal and birth cost
                assert_eq!(state.animals()[&5].hunger, 101); // contested last unit
                assert_eq!(state.animals()[&7].last_accounted, 15);
                assert_eq!(state.animals()[&7].position, FOOD);
            }
            if t == 19 {
                assert_eq!(state.animals()[&4].next_update, 83);
            }
        }
        assert_eq!(
            world_state_hash(resumed.app.world_mut()),
            world_state_hash(original.app.world_mut()),
            "tick {t}"
        );
    }
}
