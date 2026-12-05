use noumena_liquid::LiquidState;
use noumena_world::{LiquidKind, MaterialIndex};

use super::*;

#[test]
fn mid_flood_save_load_matches_uninterrupted() {
    let mut setup = config();
    setup.seed = 17;
    setup.world.levels = 336;
    let mut original = Server::new(&setup);
    let breach = IVec3::new(159, 159, 322);
    original
        .app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let pos = breach + IVec3::new(dx, dy, 0);
                    let (top, lower) = if cfg!(feature = "dev") {
                        (Shape::Floor, Tile::new(MaterialIndex(1), Shape::Solid))
                    } else {
                        (Shape::Open, Tile::new(MaterialIndex(0), Shape::Open))
                    };
                    let source = Tile::new(MaterialIndex(0), top).with_liquid(LiquidKind::Water, 7);
                    store.set_tile(generator, pos, source);
                    store.set_tile(generator, pos - IVec3::Z, lower);
                }
            }
        });
    #[cfg(feature = "dev")]
    assert!(
        !original
            .send(ClientMessage::DebugBreach(breach))
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(_)))
    );
    original.send(ClientMessage::SetSpeed(SimSpeed::X2));
    let dir = tempfile::tempdir().unwrap();
    let mut resumed = Vec::new();
    for tick in 1..=600 {
        let save_tick = tick - 1;
        if save_tick == 300 || save_tick == 307 {
            assert!(
                !original
                    .app
                    .world()
                    .resource::<LiquidState>()
                    .quiet_ticks
                    .is_empty()
            );
            let path = dir.path().join(format!("world-{save_tick}.noumena"));
            let messages = original.send(ClientMessage::Save(path.clone()));
            assert!(
                messages
                    .iter()
                    .any(|m| matches!(m, ServerMessage::SaveResult(Ok(()))))
            );
            if save_tick == 300 {
                // Keep one branch on the eager nonindexed reader with sleep
                // counters; the307 branch exercises new deferred-index admission.
                let mut reader = noumena_save::SaveReader::open(&path).unwrap();
                assert!(reader.chunk_hashes().is_some());
                let header = reader.header().clone();
                let sleep = reader.liquid_sleep().to_vec();
                let chunks = reader
                    .coords()
                    .into_iter()
                    .map(|coord| (coord, reader.chunk(coord).unwrap().unwrap()))
                    .collect();
                let (ecology, mods) = reader.take_session().unwrap();
                noumena_save::write_session(
                    &path,
                    &noumena_save::SaveData { header, chunks },
                    &sleep,
                    None,
                    &ecology,
                    &mods,
                )
                .unwrap();
                assert!(
                    noumena_save::SaveReader::open(&path)
                        .unwrap()
                        .chunk_hashes()
                        .is_none()
                );
            }
            let mut loaded = Server::new(&config());
            let messages = loaded.send(ClientMessage::Load(path));
            assert!(
                messages
                    .iter()
                    .any(|m| matches!(m, ServerMessage::LoadResult(Ok(()))))
            );
            resumed.push(loaded);
        } else if tick > 1 {
            original.update();
        }
        let expected = status(&mut original.app);
        assert_eq!(expected.tick, tick);
        for loaded in &mut resumed {
            while status(&mut loaded.app).tick < expected.tick {
                loaded.update();
            }
            assert_eq!(status(&mut loaded.app), expected, "tick {}", expected.tick);
            assert_eq!(
                loaded.app.world().resource::<LiquidState>(),
                original.app.world().resource::<LiquidState>(),
                "liquid sleep at tick {}",
                expected.tick,
            );
        }
    }
}
