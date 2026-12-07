use super::*;

#[test]
fn off_center_saved_view_validates_only_clipped_visible_inputs() {
    for (axis, anchor, visible, outside) in [
        (0, 127, 160, 32),
        (0, 31, 64, 96),
        (0, 319, 256, 224),
        (1, 127, 160, 32),
    ] {
        let mut view = IVec3::new(48, 48, 40);
        view[axis] = anchor;
        for (offset, required) in [(visible, true), (outside, false)] {
            let mut cold = view;
            cold[axis] = offset;
            let (_dir, path) = fixture_view(false, true, cold, view);
            let mut server = Server::new(&config());
            server.send(ClientMessage::SetSpeed(SimSpeed::X1));
            server.send(ClientMessage::SetSpeed(SimSpeed::Paused));
            let before = status(&mut server.app);
            let messages = server.send(ClientMessage::Load(path));
            if required {
                assert!(
                    messages
                        .iter()
                        .any(|m| matches!(m, ServerMessage::LoadResult(Err(_)))),
                    "visible chunk at {cold}, anchor={view}"
                );
                assert_eq!(status(&mut server.app), before);
            } else {
                assert!(
                    messages
                        .iter()
                        .any(|m| matches!(m, ServerMessage::LoadResult(Ok(())))),
                    "outside chunk at {cold}, anchor={view}"
                );
                let deferred = server.send(ClientMessage::ViewRegion {
                    min: cold,
                    max: cold + IVec3::ONE,
                });
                assert!(
                    deferred
                        .iter()
                        .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
                );
            }
        }
    }
}

#[test]
fn status_checks_external_compression_without_opening_committed_cold_chunks() {
    let (_dir, path) = fixture(false, false);
    let mut server = Server::new(&config());
    load(&mut server, &path);
    let mut store = server.app.world_mut().resource_mut::<ChunkStore>();
    let reads = store.payload_reads();
    let coord = ChunkCoord::of(IVec3::ZERO);
    store.insert_loaded(
        coord,
        noumena_world::Chunk::Uniform(Tile::default())
            .compressed()
            .unwrap(),
    );
    store.settle(coord);
    status(&mut server.app);
    let store = server.app.world().resource::<ChunkStore>();
    assert!(store.unchecked_compressed().is_empty());
    assert_eq!(store.payload_reads(), reads);
}

#[test]
fn external_read_fault_is_reported_once_and_replacement_recovers() {
    for due in [true, false] {
        let mut server = Server::new(&config());
        let coord = ChunkCoord::of(IVec3::new(250, 250, 8));
        let mut store = server.app.world_mut().resource_mut::<ChunkStore>();
        store.insert_loaded(coord, Chunk::Compressed(Vec::new()));
        if !due {
            store.settle(coord);
        }
        let messages = server.send(ClientMessage::SetSpeed(SimSpeed::X1));
        let fault = server
            .app
            .world()
            .resource::<noumena_sim::WorldReadError>()
            .0
            .clone();
        assert!(fault.ends_with(&empty_chunk_error()));
        assert_eq!(
            messages
                .iter()
                .filter(|m| matches!(m, ServerMessage::CommandRejected(e) if e == &fault))
                .count(),
            1
        );
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, ServerMessage::Status(_)))
        );
        assert_eq!(
            server.app.world().resource::<noumena_core::SimTick>().get(),
            u64::from(!due)
        );
        assert_eq!(noumena_server::status(&mut server.app).unwrap_err(), fault);
        assert_eq!(*server.app.world().resource::<SimSpeed>(), SimSpeed::Paused);
        assert!(!server.update().iter().any(|m| matches!(
            m,
            ServerMessage::CommandRejected(_) | ServerMessage::Status(_)
        )));
        let messages = server.send(ClientMessage::NewWorld {
            seed: 9,
            config: config().world,
        });
        assert!(
            messages
                .iter()
                .any(|m| matches!(m, ServerMessage::Status(_)))
        );
        assert!(
            !server
                .app
                .world()
                .contains_resource::<noumena_sim::WorldReadError>()
        );
    }
}

#[test]
fn external_read_fault_preserves_previous_save_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("save");
    let mut server = Server::new(&config());
    noumena_server::save_world(server.app.world_mut(), &path, VIEW).unwrap();
    let original = std::fs::read(&path).unwrap();
    server
        .app
        .world_mut()
        .resource_mut::<ChunkStore>()
        .insert_loaded(ChunkCoord::of(COLD), Chunk::Compressed(Vec::new()));
    let messages = server.send(ClientMessage::Save(path.clone()));
    let error = &server
        .app
        .world()
        .resource::<noumena_sim::WorldReadError>()
        .0;
    assert!(error.ends_with(&empty_chunk_error()));
    assert!(messages.contains(&ServerMessage::SaveResult(Err(error.clone()))));
    assert_eq!(original, std::fs::read(&path).unwrap());
}

#[cfg(feature = "dev")]
#[test]
fn external_read_fault_leaves_both_sides_of_a_breach_untouched() {
    let mut server = Server::new(&config());
    let centre = IVec3::new(31, 16, 5);
    let before = Tile::new(MaterialIndex(1), Shape::Solid);
    let bad = ChunkCoord::of(centre + IVec3::X);
    let mut store = server.app.world_mut().resource_mut::<ChunkStore>();
    store.insert_loaded(ChunkCoord::of(centre), Chunk::Uniform(before));
    store.insert_loaded(bad, Chunk::Compressed(Vec::new()));
    let error = noumena_server::debug_breach(server.app.world_mut(), centre).unwrap_err();
    assert!(error.ends_with(&empty_chunk_error()));
    assert_eq!(
        server
            .app
            .world()
            .resource::<noumena_sim::WorldReadError>()
            .0,
        error
    );
    server
        .app
        .world_mut()
        .resource_scope(|w, mut s: Mut<ChunkStore>| {
            for x in 30..=31 {
                for y in 15..=17 {
                    for z in 4..=5 {
                        assert_eq!(s.tile(w.resource(), IVec3::new(x, y, z)), before);
                    }
                }
            }
            assert!(s.unchecked_compressed().contains(&bad));
        });
}

fn empty_chunk_error() -> String {
    Chunk::Compressed(Vec::new())
        .to_tiles()
        .unwrap_err()
        .to_string()
}
