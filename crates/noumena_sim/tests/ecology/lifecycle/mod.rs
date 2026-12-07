mod catchup;
pub(crate) mod rules;
mod run;
use self::rules::Backend;
use super::plants::{garden, seed};
use bevy_ecs::prelude::*;
use noumena_sim::ecology::{EcologyConfig, EcologyState};
use noumena_sim::run_tick;
use noumena_world::{ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldGen};

#[test]
fn full_plants_establish_once_at_free_dry_neighbors_up_to_capacity() {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        plants_per_chunk: 3,
        plant_interval: 1.try_into().unwrap(),
        growth_ticks: 1.try_into().unwrap(),
        mature_biomass: 2.try_into().unwrap(),
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    let founder = app.world().resource::<EcologyState>().plants()[&1];
    assert!(run_tick(app.world_mut()));
    let plants = app.world().resource::<EcologyState>().plants();
    assert_eq!(plants.len(), 2);
    let child = plants[&2];
    assert_eq!(child.position.distance_squared(founder.position), 1);
    assert_eq!(plants[&1].biomass, 1);
    assert_eq!(
        (child.age_ticks, child.last_accounted, child.next_update),
        (0, 1, 2)
    );
    for _ in 0..8 {
        assert!(run_tick(app.world_mut()));
    }
    let s = app.world().resource::<EcologyState>();
    assert_eq!(s.plants().len(), 3);
    assert_eq!(s.last_id(), 3);
    for (&id, p) in s.plants() {
        assert_eq!(s.nearby_edible(p.position, 0), [id]);
    }
}

#[test]
fn later_flooding_kills_rooted_grass_at_the_next_batch_before_spreading() {
    for backend in Backend::ALL {
        flooded(backend);
    }
}
fn flooded(backend: Backend) {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        plant_interval: 1.try_into().unwrap(),
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    backend.install(&mut app);
    let founder = app.world().resource::<EcologyState>().plants()[&1];
    app.world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| {
            let grass = w
                .resource::<MaterialRegistry>()
                .index_of("noumena.base:grass")
                .unwrap();
            let flood = Tile::new(grass, Shape::Floor).with_liquid(LiquidKind::Water, 1);
            store.set_tile(w.resource::<WorldGen>(), founder.position, flood);
        });
    assert!(run_tick(app.world_mut()));
    let s = app.world().resource::<EcologyState>();
    assert!(s.plants().is_empty());
    assert!(s.nearby_edible(founder.position, 2).is_empty());
}

#[test]
fn grazing_settles_credit_once_and_zero_biomass_reenters_the_food_index() {
    let config = EcologyConfig {
        initial_plants: 1,
        plants_per_chunk: 1,
        plant_interval: 3.try_into().unwrap(),
        growth_ticks: 2.try_into().unwrap(),
        mature_biomass: 6.try_into().unwrap(),
        ..Default::default()
    };
    let mut app = garden(config.clone());
    seed(&mut app, 0).unwrap();
    let p = app.world().resource::<EcologyState>().plants()[&1].position;
    for _ in 0..7 {
        assert!(run_tick(app.world_mut()));
    }
    {
        let mut s = app.world_mut().resource_mut::<EcologyState>();
        assert_eq!(s.consume(1, 100, 7, &config), 6);
        assert_eq!(s.consume(1, 100, 7, &config), 0);
        assert!(s.nearby_edible(p, 0).is_empty());
        assert_eq!(s.plants()[&1].growth_remainder, 0);
    }
    for _ in 0..5 {
        assert!(run_tick(app.world_mut()));
    }
    let s = app.world().resource::<EcologyState>();
    assert_eq!(s.nearby_edible(p, 0), [1]);
    let plant = s.plants()[&1];
    assert_eq!(u64::from(plant.biomass), (plant.last_accounted - 7) / 2);
}
