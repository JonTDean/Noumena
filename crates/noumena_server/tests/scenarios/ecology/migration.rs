#[path = "../../../../noumena_save/tests/ecology/fixtures.rs"]
mod fixtures;
use super::*;
use noumena_core::SimTick;
use noumena_liquid::LiquidState;
use noumena_save::SaveReader;
use noumena_sim::{SimSpeed, run_tick, world_state_hash};
use noumena_world::{ChunkCoord, ChunkStore, MaterialRegistry, WorldGen, world_hash};

#[test]
fn actual_v1_world_liquids_and_clock_survive_resave_and_resume() {
    for (bytes, quiet, indexed) in fixtures::legacy_cases() {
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
        let v3 = dir.path().join("resaved-v3");
        save_world(original.app.world_mut(), &v3, view).unwrap();
        assert_eq!(
            &std::fs::read(&v3).unwrap()[8..12],
            &noumena_save::SAVE_FORMAT_VERSION.to_le_bytes()
        );
        assert_eq!(SaveReader::open(&v3).unwrap().coords().len(), 2);
        let mut resumed = Server::new(&config());
        assert_eq!(load_world(resumed.app.world_mut(), &v3).unwrap(), view);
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

#[test]
fn frozen_v2_maps_zero_to_wide_ids_and_preserves_the_worlds_effective_grass_profile() {
    use noumena_server::load_world_with_packages;
    use noumena_sim::{
        ModRuntime, base_packages,
        ecology::{MEADOW_GRASS, MEADOW_GRAZER},
    };
    let dir = tempfile::tempdir().unwrap();
    let addon = dir.path().join("early");
    std::fs::create_dir(&addon).unwrap();
    std::fs::write(
        addon.join("package.toml"),
        "id='aaa.test'\nversion='1.0.0'\napi={major=0,minor=1}\ndata=['data.toml']\n",
    )
    .unwrap();
    let defs = (0..260)
        .map(|i| format!("[[definitions]]\nid='aaa.test:event_{i}'\nkind='event'\n"))
        .collect::<String>();
    std::fs::write(addon.join("data.toml"), defs).unwrap();
    let packages = base_packages(&[addon]).unwrap();
    let wide = |name| packages.registry().id(name).unwrap();
    let (grass, grazer) = (wide(MEADOW_GRASS), wide(MEADOW_GRAZER));
    assert!(grass > 255 && grazer > 255);
    let fingerprint = packages.package("noumena.base").unwrap().fingerprint();
    let path = dir.path().join("old");
    let bytes = include_str!("../../../../noumena_save/tests/ecology/fixtures/founders-v2.hex")
        .split_whitespace()
        .map(|x| u8::from_str_radix(x, 16).unwrap())
        .collect::<Vec<_>>();
    std::fs::write(&path, bytes).unwrap();
    let mut server = Server::new(&config());
    let view = load_world_with_packages(server.app.world_mut(), &path, packages.clone()).unwrap();
    let world = server.app.world();
    let state = world.resource::<EcologyState>();
    assert_eq!(state.last_id(), 8);
    assert_eq!(state.plants()[&3].species.0, grass);
    assert_eq!(state.animals()[&4].species.0, grazer);
    assert_eq!(state.population_counts(), (1, 1));
    assert!(state.animals_seeded());
    assert_eq!(world.resource::<ChunkStore>().pending_chunks(), 1);
    let save = dir.path().join("v3");
    save_world(server.app.world_mut(), &save, view).unwrap();
    let (native, mods) = SaveReader::open(&save).unwrap().take_session().unwrap();
    let retained = mods.grass_override.unwrap();
    assert_eq!(
        (
            retained.plant_interval,
            retained.growth_ticks,
            retained.mature_biomass,
            retained.lifespan
        ),
        (1, 3, 7, 99)
    );
    assert_eq!(native.plants[0].next_update, 43);
    assert_eq!(native.animals[0].last_accounted, 39);
    assert_eq!(
        mods.packages
            .iter()
            .find(|p| p.id == "noumena.base")
            .unwrap()
            .content,
        fingerprint
    );
    assert!(mods.records.is_empty());
    let mut resumed = Server::new(&config());
    load_world_with_packages(resumed.app.world_mut(), &save, packages).unwrap();
    for _ in 0..6 {
        assert_eq!(
            world_state_hash(server.app.world_mut()),
            world_state_hash(resumed.app.world_mut())
        );
        for app in [&mut server.app, &mut resumed.app] {
            assert!(run_tick(app.world_mut()));
            assert!(
                app.world()
                    .resource::<ModRuntime>()
                    .state()
                    .systems()
                    .all(|(_, status)| status == noumena_mod_host::runtime::SystemStatus::Enabled)
            );
        }
    }
}
