mod support;

use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_core::SimSeed;
use noumena_server::{ClientMessage, ServerMessage};
use noumena_sim::SimSpeed;
use noumena_world::{ChunkStore, Shape, Tile, WorldGen};
use support::{Server, config};

fn status(app: &mut bevy_app::App) -> noumena_server::ServerStatus {
    noumena_server::status(app).unwrap()
}

fn edit(server: &mut Server, pos: IVec3) {
    server
        .app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            store.set_tile(
                world.resource::<WorldGen>(),
                pos,
                Tile::new(noumena_world::MaterialIndex(1), Shape::Open).with_flags(1),
            );
        });
}

fn saved_world() -> (tempfile::TempDir, Server) {
    let mut server = Server::new(&config());
    edit(&mut server, IVec3::new(20, 20, 4));
    edit(&mut server, IVec3::new(50, 20, 4));
    edit(&mut server, IVec3::new(80, 20, 4));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    let messages = server.send(ClientMessage::Save(path));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
    );
    (dir, server)
}

#[test]
fn new_world_resets_state() {
    let (.., mut server) = saved_world();
    let before = status(&mut server.app);
    let at = IVec3::new(20, 20, 4);
    let view = ClientMessage::ViewRegion {
        min: at,
        max: at + IVec3::ONE,
    };
    server.send(view.clone());
    server.send(ClientMessage::SetSpeed(SimSpeed::X2));
    server.send(ClientMessage::SetSpeed(SimSpeed::Paused));
    let replacement = config().world;
    let messages = server.send(ClientMessage::NewWorld {
        seed: 41,
        config: replacement.clone(),
    });
    assert!(
        matches!(messages.first(), Some(ServerMessage::WorldReset { seed: 41, config, .. }) if *config == replacement)
    );
    assert!(!messages.iter().any(|m| matches!(
        m,
        ServerMessage::ChunkSlice { .. } | ServerMessage::SliceDelta { .. }
    )));
    let after = status(&mut server.app);
    assert_eq!(after.tick, 0);
    assert_eq!(server.app.world().resource::<SimSeed>().0, 41);
    assert_ne!(after.state_hash, before.state_hash);
    assert!(
        server
            .send(view)
            .iter()
            .any(|m| matches!(m, ServerMessage::ChunkSlice { .. }))
    );
}

#[test]
fn load_reports_progress() {
    let (dir, mut original) = saved_world();
    let mut loaded = Server::new(&config());
    loaded.update();
    let path = dir.path().join("world.noumena");
    let messages = loaded.send(ClientMessage::Load(path));
    let progress: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            ServerMessage::LoadProgress { loaded, total } => Some((*loaded, *total)),
            _ => None,
        })
        .collect();
    assert_eq!(progress, [(0, 3), (1, 3), (2, 3), (3, 3)]);
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::LoadResult(Ok(()))))
    );
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::WorldReset { seed: 7, .. }))
    );
    assert_eq!(status(&mut loaded.app), status(&mut original.app));
}

#[test]
fn rejected_load_preserves_world() {
    let (dir, mut server) = saved_world();
    let before = status(&mut server.app);
    let path = dir.path().join("world.noumena");
    let mut data = std::fs::read(&path).unwrap();
    *data.last_mut().unwrap() ^= 1;
    std::fs::write(&path, data).unwrap();
    let messages = server.send(ClientMessage::Load(path));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::LoadResult(Err(_))))
    );
    assert!(!messages.iter().any(|m| matches!(
        m,
        ServerMessage::WorldReset { .. }
            | ServerMessage::LoadProgress {
                loaded: 3,
                total: 3
            }
    )));
    assert_eq!(status(&mut server.app), before);
}

#[path = "scenarios/flood.rs"]
mod flood;

#[test]
fn load_publishes_the_saved_material_order_before_slices() {
    use noumena_save::write_save;
    use noumena_world::{MaterialRegistry, base_materials, to_save};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    let mut server = Server::new(&config());
    let notice = server.update();
    assert!(
        matches!(&notice[0], ServerMessage::WorldReset { materials, .. }
        if materials[0] == "noumena.base:air")
    );
    let mut registry = MaterialRegistry::default();
    for def in base_materials().into_iter().rev() {
        registry.register(def).unwrap();
    }
    let expected = registry.ids();
    let generator = server.app.world().resource::<WorldGen>();
    let data = to_save(
        generator,
        &registry,
        &ChunkStore::default(),
        0,
        0,
        IVec3::ZERO,
    )
    .unwrap();
    write_save(&path, &data).unwrap();

    server.tx.send(ClientMessage::Load(path)).unwrap();
    let messages = server.send(ClientMessage::ViewRegion {
        min: IVec3::new(120, 120, 31),
        max: IVec3::new(121, 121, 32),
    });
    let reset = messages
        .iter()
        .position(
            |m| matches!(m, ServerMessage::WorldReset { materials, .. } if *materials == expected),
        )
        .unwrap();
    let slice = messages
        .iter()
        .position(|m| matches!(m, ServerMessage::ChunkSlice { .. }))
        .unwrap();
    assert!(reset < slice);
}

#[test]
fn saving_to_a_directory_reports_failure_without_changing_state() {
    let (dir, mut server) = saved_world();
    let before = status(&mut server.app);
    let messages = server.send(ClientMessage::Save(dir.path().to_owned()));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Err(_))))
    );
    assert_eq!(status(&mut server.app), before);
}

#[path = "deferred/mod.rs"]
mod deferred;

#[path = "scenarios/ecology/save.rs"]
mod ecology;
