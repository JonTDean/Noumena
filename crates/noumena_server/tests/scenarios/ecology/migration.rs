use super::*;
use noumena_core::SimTick;
use noumena_liquid::LiquidState;
use noumena_save::SaveReader;
use noumena_sim::{SimSpeed, run_tick, world_state_hash};
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen, world_hash};

#[test]
fn actual_v1_world_liquids_and_clock_survive_resave_and_resume() {
    for (hex, quiet, indexed) in [
        (
            include_str!("../../../../noumena_save/tests/ecology/fixtures/plain.hex"),
            false,
            false,
        ),
        (
            include_str!("../../../../noumena_save/tests/ecology/fixtures/sleep.hex"),
            true,
            false,
        ),
        (
            include_str!("../../../../noumena_save/tests/ecology/fixtures/indexed.hex"),
            true,
            true,
        ),
    ] {
        let digits: String = hex.split_whitespace().collect();
        let bytes: Vec<u8> = digits
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("actual-v1");
        std::fs::write(&path, bytes).unwrap();
        let mut original = Server::new(&config());
        let view = load_world(original.app.world_mut(), &path).unwrap();
        assert_eq!(view, IVec3::new(32, 32, 18));
        let world = original.app.world();
        let store = world.resource::<ChunkStore>();
        assert_eq!(store.pending_chunks(), usize::from(indexed));
        let coord = ChunkCoord(IVec3::Z);
        assert_eq!(store.unsettled(), [coord].into());
        assert_eq!(
            world
                .resource::<LiquidState>()
                .quiet_ticks
                .get(&coord)
                .copied(),
            quiet.then_some(3)
        );
        assert_eq!(world.resource::<SimTick>().get(), 42);
        assert_eq!(*world.resource::<SimSpeed>(), SimSpeed::X1);
        assert_eq!(world.resource::<EcologyState>().population_counts(), (0, 0));
        assert_eq!(*world.resource::<RequestedView>(), RequestedView::default());
        assert_eq!(
            world_hash(
                world.resource::<WorldGen>(),
                world.resource::<MaterialRegistry>(),
                store
            ),
            0x805642423ed4dbd1
        );
        let v2 = dir.path().join("resaved-v2");
        save_world(original.app.world_mut(), &v2, view).unwrap();
        assert_eq!(&std::fs::read(&v2).unwrap()[8..12], &2u32.to_le_bytes());
        assert_eq!(SaveReader::open(&v2).unwrap().coords().len(), 2);
        let mut resumed = Server::new(&config());
        assert_eq!(load_world(resumed.app.world_mut(), &v2).unwrap(), view);
        for t in 43..=50 {
            for server in [&mut original, &mut resumed] {
                assert!(run_tick(server.app.world_mut()));
            }
            assert_eq!(
                world_state_hash(original.app.world_mut()),
                world_state_hash(resumed.app.world_mut()),
                "tick {t}"
            );
            assert_eq!(
                original.app.world().resource::<LiquidState>(),
                resumed.app.world().resource::<LiquidState>()
            );
        }
    }
}
