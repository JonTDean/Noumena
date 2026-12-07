mod failures;
mod ticks;
mod view;
use super::*;
use noumena_save::write_save_indexed;
use noumena_world::{Chunk, ChunkCoord, LiquidKind, MaterialIndex, MaterialRegistry, to_save};

const VIEW: IVec3 = IVec3::new(48, 48, 40);
const COLD: IVec3 = IVec3::new(240, 240, 40);

fn fixture(awake: bool, corrupt: bool) -> (tempfile::TempDir, std::path::PathBuf) {
    fixture_at(awake, corrupt, COLD)
}

fn fixture_at(awake: bool, corrupt: bool, cold: IVec3) -> (tempfile::TempDir, std::path::PathBuf) {
    fixture_view(awake, corrupt, cold, VIEW)
}

fn fixture_view(
    awake: bool,
    corrupt: bool,
    cold: IVec3,
    view: IVec3,
) -> (tempfile::TempDir, std::path::PathBuf) {
    let mut setup = config();
    setup.world.levels = 64;
    let mut server = Server::new(&setup);
    server
        .app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            let open = Tile::new(MaterialIndex(0), Shape::Open);
            for pos in [VIEW, cold, IVec3::new(176, 240, 40)] {
                let coord = ChunkCoord::of(pos);
                store.insert_loaded(coord, Chunk::Uniform(open));
                store.settle(coord);
            }
            store.set_tile(generator, VIEW, open.with_flags(11));
            store.set_tile(
                generator,
                IVec3::new(191, 240, 40),
                open.with_liquid(LiquidKind::Water, 7),
            );
            store.set_tile(
                generator,
                IVec3::new(191, 240, 39),
                Tile::new(MaterialIndex(1), Shape::Solid),
            );
            for coord in store.unsettled() {
                store.settle(coord);
            }
            if awake {
                store.wake(generator, ChunkCoord::of(IVec3::new(176, 240, 40)));
            }
        });
    let world = server.app.world();
    let store = world.resource::<ChunkStore>();
    let hashes = store.chunk_hashes();
    let mut data = to_save(
        world.resource::<WorldGen>(),
        world.resource::<MaterialRegistry>(),
        store,
        0,
        0,
        view,
    )
    .unwrap();
    if corrupt {
        data.chunks
            .iter_mut()
            .find(|(c, _)| *c == ChunkCoord::of(cold).0.to_array())
            .unwrap()
            .1 = vec![0xde, 0xad];
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.nsave");
    write_save_indexed(&path, &data, &[], &hashes).unwrap();
    (dir, path)
}

fn load(server: &mut Server, path: &std::path::Path) -> Vec<ServerMessage> {
    let messages = server.send(ClientMessage::Load(path.to_owned()));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::LoadResult(Ok(()))))
    );
    messages
}

#[test]
fn successful_load_announces_saved_view_and_actual_payload_progress() {
    let (_dir, path) = fixture(false, false);
    let mut server = Server::new(&config());
    let messages = load(&mut server, &path);
    assert!(messages.iter().any(|m| matches!(m,
        ServerMessage::WorldReset { view: Some(view), .. } if *view == VIEW)));
    let progress: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            ServerMessage::LoadProgress { loaded, total } => Some((*loaded, *total)),
            _ => None,
        })
        .collect();
    assert_eq!(progress.last(), Some(&(1, 3)));
    assert_eq!(
        server.app.world().resource::<ChunkStore>().payload_reads(),
        1
    );
}

#[test]
fn real_save_restores_top_level_and_even_width_view_at_a_chunk_boundary() {
    let mut setup = config();
    setup.world.levels = 64;
    let mut server = Server::new(&setup);
    let min = IVec3::new(2 * 32, 3 * 32, 28);
    let max = IVec3::new(6 * 32, 6 * 32, 33);
    server
        .app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            for x in 2..6 {
                for y in 3..6 {
                    let pos = IVec3::new(x * 32, y * 32, 32);
                    store.set_tile(
                        generator,
                        pos,
                        Tile::new(MaterialIndex(1), Shape::Floor).with_flags(11),
                    );
                }
            }
            for coord in store.unsettled() {
                store.settle(coord);
            }
        });
    server.send(ClientMessage::ViewRegion { min, max });
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("actual.nsave");
    assert!(
        server
            .send(ClientMessage::Save(path.clone()))
            .iter()
            .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
    );
    let messages = load(&mut server, &path);
    let anchor = messages
        .iter()
        .find_map(|m| match m {
            ServerMessage::WorldReset { view, .. } => *view,
            _ => None,
        })
        .unwrap();
    assert_eq!(anchor, IVec3::new(128, 144, 32));
    assert_eq!(
        server.app.world().resource::<ChunkStore>().payload_reads(),
        12
    );
    let chunks = noumena_world::saved_view_chunks(&setup.world, anchor);
    for x in 2..6 {
        for y in 3..6 {
            assert!(chunks.contains(&ChunkCoord(IVec3::new(x, y, 2))));
        }
    }
    let mut count = 0;
    let mut messages = server.send(ClientMessage::ViewRegion { min, max });
    for _ in 0..8 {
        count += messages
            .iter()
            .filter(|m| matches!(m, ServerMessage::ChunkSlice { .. }))
            .count();
        messages = server.update();
    }
    assert_eq!(count, 60);
    assert_eq!(
        server.app.world().resource::<ChunkStore>().payload_reads(),
        12
    );
}

#[test]
fn saved_anchor_uses_unclipped_camera_center_at_the_world_edge() {
    let mut server = Server::new(&config());
    server.send(ClientMessage::ViewRegion {
        min: IVec3::new(-64, -48, 16),
        max: IVec3::new(64, 48, 21),
    });
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("edge.nsave");
    server.send(ClientMessage::Save(path.clone()));
    let reader = noumena_save::SaveReader::open(&path).unwrap();
    assert_eq!(reader.header().view, [0, 0, 20]);
}
