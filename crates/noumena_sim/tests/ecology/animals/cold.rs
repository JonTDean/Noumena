use super::{founders, garden, seed};
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_sim::{
    WorldReadError,
    ecology::{EcologyConfig, EcologyState},
    run_tick,
};
use noumena_world::{Chunk, ChunkCoord, ChunkStore};

#[test]
fn corrupt_settled_animal_domain_stalls_before_any_due_plant_or_animal() {
    let mut app = garden(EcologyConfig {
        initial_plants: 1,
        initial_animals: 1,
        plant_interval: 1.try_into().unwrap(),
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    founders(&mut app, 0).unwrap();
    let a = app.world().resource::<EcologyState>().animals()[&2];
    for _ in 1..a.next_update {
        assert!(run_tick(app.world_mut()));
    }
    let s = app.world().resource::<EcologyState>();
    let plants = s.plants().clone();
    let last = s.last_id();
    // All local columns are in chunk 0,0. A neighboring Z chunk is outside plant/spread inputs.
    let home = ChunkCoord::of(a.position);
    let dz = if (a.position.z % 16) < 8 { -1 } else { 1 };
    let required = ChunkCoord(home.0 + IVec3::Z * dz);
    assert!(required.0.z >= 0);
    let sentinel = ChunkCoord(home.0 + IVec3::Z * 3);
    let mut store = app.world_mut().resource_mut::<ChunkStore>();
    for c in [required, sentinel] {
        store.insert_loaded(c, Chunk::Compressed(vec![1, 2, 3]));
        store.settle(c);
    }
    assert!(store.unsettled().is_empty());
    assert!(!run_tick(app.world_mut()));
    assert!(app.world().contains_resource::<WorldReadError>());
    assert_eq!(app.world().resource::<SimTick>().get(), a.next_update - 1);
    let state = app.world().resource::<EcologyState>();
    assert_eq!(state.plants(), &plants);
    assert_eq!(state.animals()[&2], a);
    assert_eq!(state.last_id(), last);
    assert!(
        app.world()
            .resource::<ChunkStore>()
            .unchecked_compressed()
            .contains(&sentinel)
    );
}
