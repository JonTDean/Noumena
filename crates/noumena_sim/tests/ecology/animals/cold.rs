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
    check_domain_fault(false);
}

#[test]
fn corrupt_deferred_animal_domain_preserves_clock_ecology_and_cold_sentinel() {
    check_domain_fault(true);
}

fn check_domain_fault(deferred: bool) {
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
    let sentinel = ChunkCoord(IVec3::Z * if home.0.z <= 1 { 3 } else { 0 });
    if deferred {
        let store = deferred_fault(app.world(), required, sentinel, a.position);
        assert_eq!((store.pending_chunks(), store.payload_reads()), (2, 0));
        app.insert_resource(store);
    } else {
        let mut store = app.world_mut().resource_mut::<ChunkStore>();
        for c in [required, sentinel] {
            store.insert_loaded(c, Chunk::Compressed(vec![1, 2, 3]));
            store.settle(c);
        }
    }
    assert!(app.world().resource::<ChunkStore>().unsettled().is_empty());
    assert!(!run_tick(app.world_mut()));
    assert!(app.world().contains_resource::<WorldReadError>());
    assert_eq!(app.world().resource::<SimTick>().get(), a.next_update - 1);
    let state = app.world().resource::<EcologyState>();
    assert_eq!(state.plants(), &plants);
    assert_eq!(state.animals()[&2], a);
    assert_eq!(state.last_id(), last);
    let store = app.world().resource::<ChunkStore>();
    assert!(store.unsettled().is_empty());
    if deferred {
        assert_eq!((store.pending_chunks(), store.payload_reads()), (2, 1));
    } else {
        assert!(store.unchecked_compressed().contains(&sentinel));
    }
}

fn deferred_fault(
    w: &bevy_ecs::world::World,
    required: ChunkCoord,
    sentinel: ChunkCoord,
    view: IVec3,
) -> ChunkStore {
    use noumena_save::{SaveReader, write_save_indexed};
    use noumena_world::{
        MaterialRegistry, Tile, WorldGen, base_materials, from_save_indexed, to_save,
    };
    let mut store = ChunkStore::default();
    for c in [required, sentinel] {
        store.insert_loaded(c, Chunk::Uniform(Tile::default()));
        store.settle(c);
    }
    let data = to_save(
        w.resource::<WorldGen>(),
        w.resource::<MaterialRegistry>(),
        &store,
        0,
        1,
        view,
    )
    .unwrap();
    let mut hashes = store.chunk_hashes();
    hashes
        .iter_mut()
        .find(|h| h.0 == required.0.to_array())
        .unwrap()
        .1 ^= 1;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cold-grazer.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    from_save_indexed(SaveReader::open(&path).unwrap(), &base_materials())
        .unwrap()
        .store
}
