use super::*;
use bevy_ecs::prelude::Mut;
use noumena_sim::{run_tick, world_state_hash};
use noumena_world::{ChunkCoord, MaterialIndex, Shape, Tile};

#[test]
fn stranded_animal_and_terminal_records_round_trip_without_settling_or_reseeding() {
    let mut live = scenario();
    let pos = live.app.world().resource::<EcologyState>().animals()[&4].position;
    live.app
        .world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| {
            store.set_tile(w.resource(), pos, Tile::new(MaterialIndex(1), Shape::Solid));
            for c in store.unsettled() {
                store.settle(c);
            }
        });
    let (mut terrain, mut data) = capture(&live);
    let hashes = live.app.world().resource::<ChunkStore>().chunk_hashes();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("terminal");
    terrain.header.tick = u64::MAX - 1;
    for p in &mut data.plants {
        p.last_accounted = u64::MAX - 1;
        p.next_update = u64::MAX;
    }
    for a in &mut data.animals {
        a.last_accounted = u64::MAX - 1;
        a.next_update = u64::MAX;
    }
    write_save_ecology(&path, &terrain, &[], &hashes, &data).unwrap();
    load_world(live.app.world_mut(), &path).unwrap();
    assert_eq!(
        live.app.world().resource::<EcologyState>().animals()[&4].position,
        pos
    );
    assert!(run_tick(live.app.world_mut()));
    let before = world_state_hash(live.app.world_mut());
    save_world(live.app.world_mut(), &path, ChunkCoord::of(pos).origin()).unwrap();
    let mut resumed = Server::new(&config());
    load_world(resumed.app.world_mut(), &path).unwrap();
    assert_eq!(world_state_hash(resumed.app.world_mut()), before);
    let a = resumed.app.world().resource::<EcologyState>().animals()[&4];
    assert_eq!(
        (a.position, a.last_accounted, a.next_update),
        (pos, u64::MAX, u64::MAX)
    );
    assert!(!run_tick(resumed.app.world_mut()));
}

#[test]
fn established_empty_populations_keep_founding_marker_and_allocator() {
    let mut live = scenario();
    let (terrain, mut data) = capture(&live);
    let hashes = live.app.world().resource::<ChunkStore>().chunk_hashes();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("extinct");
    data.plants.clear();
    data.animals.clear();
    for last_id in [0, u64::MAX] {
        data.last_id = last_id;
        write_save_ecology(&path, &terrain, &[], &hashes, &data).unwrap();
        load_world(live.app.world_mut(), &path).unwrap();
        assert!(run_tick(live.app.world_mut()));
        save_world(live.app.world_mut(), &path, IVec3::ZERO).unwrap();
        let (saved, mods) = noumena_save::SaveReader::open(&path)
            .unwrap()
            .take_session()
            .unwrap();
        assert_eq!(mods.last_id, data.last_id);
        assert_eq!(saved.habitat, data.habitat);
        assert!(saved.animals_seeded && saved.plants.is_empty() && saved.animals.is_empty());
    }
}
