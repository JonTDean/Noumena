use super::*;
use noumena_sim::{run_tick, world_state_hash};
use noumena_world::{Chunk, ChunkCoord, MaterialIndex, Shape, Tile};

#[test]
fn due_ecology_admission_and_later_barrier_keep_unrelated_chunks_cold() {
    let mut live = scenario();
    let sentinel = ChunkCoord(IVec3::new(8, 8, 0));
    let mut store = live.app.world_mut().resource_mut::<ChunkStore>();
    store.insert_loaded(
        sentinel,
        Chunk::Uniform(Tile::new(MaterialIndex(0), Shape::Open)),
    );
    store.settle(sentinel);
    let hashes = store.chunk_hashes();
    let (mut terrain, mut data) = capture(&live);
    assert_eq!(terrain.chunks.len(), 2);
    assert!(terrain.header.awake.is_empty());
    let due = ChunkCoord::of(super::super::replay::FOOD);
    terrain
        .chunks
        .iter_mut()
        .find(|(c, _)| *c == due.0.to_array())
        .unwrap()
        .1 = vec![0xff];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cold");
    write_save_ecology(&path, &terrain, &[], &hashes, &data).unwrap();
    rejected(&mut live, &path);
    data.plants.clear();
    for a in &mut data.animals {
        a.last_accounted = 8;
        a.next_update = 12;
    }
    write_save_ecology(&path, &terrain, &[], &hashes, &data).unwrap();
    load_world(live.app.world_mut(), &path).unwrap();
    assert_eq!(live.app.world().resource::<ChunkStore>().payload_reads(), 0);
    assert!(run_tick(live.app.world_mut()));
    let before = world_state_hash(live.app.world_mut());
    assert!(!run_tick(live.app.world_mut()));
    assert_eq!(world_state_hash(live.app.world_mut()), before);
    assert_eq!(
        live.app.world().resource::<noumena_core::SimTick>().get(),
        11
    );
    assert!(live.app.world().contains_resource::<WorldReadError>());
    assert_eq!(live.app.world().resource::<ChunkStore>().payload_reads(), 1);
    assert!(
        live.app
            .world()
            .resource::<ChunkStore>()
            .unsettled()
            .is_empty()
    );
}
