#[path = "admission/mod.rs"]
mod admission;
#[path = "migration.rs"]
mod migration;
#[path = "packages/mod.rs"]
mod packages;
#[path = "replay.rs"]
mod replay;
#[path = "stream.rs"]
mod stream;
use crate::support::{Server, config};
use bevy_math::IVec3;
use noumena_mod_host::{
    package::PackageSet,
    runtime::{NativeRule, Runtime, SandboxEngine},
};
use noumena_mod_sdk::{Chunk, Host, HostResult, MigrationHost, PlanHost, Rule};
use noumena_server::{ClientMessage, load_world, save_world};
use noumena_sim::ecology::{EcologyState, RequestedView};
use std::{collections::BTreeMap, path::Path, sync::Arc};

/// An explicitly injected native implementation that the manifest cannot identify.
struct Inert;

impl Rule for Inert {
    fn initialize(&self, _: &mut dyn Host) -> HostResult<Vec<u8>> {
        Ok(Vec::new())
    }
    fn plan(&self, _: &dyn PlanHost, _: &str, _: &[u8]) -> HostResult<Vec<Chunk>> {
        Ok(Vec::new())
    }
    fn run(&self, _: &mut dyn Host, _: &str, state: &[u8]) -> HostResult<Vec<u8>> {
        Ok(state.to_vec())
    }
    fn migrate(&self, _: &mut dyn MigrationHost, _: u32, _: u32, s: &[u8]) -> HostResult<Vec<u8>> {
        Ok(s.to_vec())
    }
}

#[test]
fn an_unidentified_native_implementation_is_refused_before_anything_is_written() {
    let mut server = Server::new(&config());
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content/base");
    let set = PackageSet::load(&[base]).expect("the base package");
    let engine = SandboxEngine::new().expect("sandbox engine");
    let natives = BTreeMap::from([("noumena.base".to_owned(), Box::new(Inert) as NativeRule)]);
    let runtime = Runtime::from_package_set(&engine, &set, natives).expect("runtime");
    let installed = noumena_sim::install_mods(server.app.world_mut(), runtime, Arc::new(set));
    installed.expect("installed over the base package");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("world.noumena");
    let error = save_world(server.app.world_mut(), &path, IVec3::ZERO).unwrap_err();
    assert!(error.contains("package identity"), "{error}");
    assert!(!path.exists(), "nothing written");
}

#[test]
fn normal_fresh_sessions_save_installed_public_rules_and_resume_without_refounding() {
    use noumena_server::build_fresh_server_app;
    use noumena_sim::{ModRuntime, run_tick, world_state_hash};
    let config = Default::default();
    let mut original = build_fresh_server_app(&config).unwrap();
    assert!(original.world().contains_resource::<ModRuntime>());
    assert!(run_tick(original.world_mut()));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session");
    save_world(original.world_mut(), &path, IVec3::ZERO).unwrap();
    let mut reader = noumena_save::SaveReader::open(&path).unwrap();
    let (ecology, mods) = reader.take_session().unwrap();
    assert!(!ecology.animals.is_empty() && mods.packages.iter().any(|p| p.id == "noumena.base"));
    let mut resumed = build_fresh_server_app(&config).unwrap();
    load_world(resumed.world_mut(), &path).unwrap();
    for _ in 0..3 {
        assert_eq!(
            world_state_hash(original.world_mut()),
            world_state_hash(resumed.world_mut())
        );
        assert!(run_tick(original.world_mut()) && run_tick(resumed.world_mut()));
    }
}

#[test]
fn new_world_seeds_both_populations_and_load_restores_the_saved_tier() {
    let mut server = Server::new(&config());
    let announced = server.send(ClientMessage::NewWorld {
        seed: 0,
        config: Default::default(),
    });
    let state = server
        .app
        .world()
        .get_resource::<EcologyState>()
        .expect("fresh ecology installed");
    assert_eq!(state.population_counts(), (96, 16));
    let focus = announced
        .iter()
        .find_map(|m| match m {
            noumena_server::ServerMessage::WorldReset { view, .. } => *view,
            _ => None,
        })
        .expect("fresh focus on a founder");
    assert!(
        state.plants().values().any(|p| p.position == focus)
            || state.animals().values().any(|a| a.position == focus)
    );
    let founders = state.animals().clone();
    assert!(founders.values().any(|a| ![4, 64].contains(&a.next_update)));
    let anchor = state.plants()[&1].position;
    let early = tempfile::tempdir().unwrap();
    let path = early.path().join("before-subscription");
    server.send(ClientMessage::Save(path.clone()));
    let mut restored = noumena_server::build_server_app(&config());
    assert_eq!(load_world(restored.world_mut(), &path).unwrap(), focus);
    server.send(ClientMessage::ViewRegion {
        min: anchor,
        max: anchor + IVec3::ONE,
    });
    let view = *server.app.world().resource::<RequestedView>();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fresh");
    save_world(server.app.world_mut(), &path, anchor).unwrap();
    server.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::ZERO,
    });
    assert_eq!(load_world(server.app.world_mut(), &path).unwrap(), anchor);
    assert_eq!(
        server
            .app
            .world()
            .resource::<EcologyState>()
            .population_counts(),
        (96, 16)
    );
    assert_eq!(
        server.app.world().resource::<EcologyState>().animals(),
        &founders
    );
    assert_eq!(*server.app.world().resource::<RequestedView>(), view);
}

#[test]
fn an_empty_tiny_world_saves_the_clamped_default_before_any_subscription() {
    let mut config = config();
    config.world.width = 32;
    config.world.depth = 32;
    let mut server = Server::new(&config);
    assert!(server.update().iter().any(|m| matches!(
        m,
        noumena_server::ServerMessage::WorldReset { view: None, .. }
    )));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty");
    server.send(ClientMessage::Save(path.clone()));
    assert_eq!(
        load_world(server.app.world_mut(), &path).unwrap(),
        IVec3::new(16, 31, 20)
    );
}

#[test]
fn load_before_attaching_protocol_retains_saved_camera_and_separate_tier() {
    use noumena_server::{ServerMessage, add_protocol, build_server_app};
    use std::sync::mpsc::channel;
    let mut source = Server::new(&config());
    source.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::splat(4),
    });
    let tier = *source.app.world().resource::<RequestedView>();
    let anchor = IVec3::new(200, 123, 12);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("source");
    let resaved = dir.path().join("resaved");
    save_world(source.app.world_mut(), &path, anchor).unwrap();
    let mut app = build_server_app(&config());
    assert_eq!(load_world(app.world_mut(), &path).unwrap(), anchor);
    let (commands, rx) = channel();
    let (tx, messages) = channel();
    add_protocol(&mut app, rx, tx);
    assert!(
        messages
            .try_iter()
            .any(|m| matches!(m, ServerMessage::WorldReset {view: Some(p), ..} if p == anchor))
    );
    commands.send(ClientMessage::Save(resaved.clone())).unwrap();
    app.update();
    let mut reader = noumena_save::SaveReader::open(&resaved).unwrap();
    assert_eq!(reader.header().view, anchor.to_array());
    assert_eq!(*app.world().resource::<RequestedView>(), tier);
    assert_eq!(
        reader.take_session().unwrap().0.view,
        noumena_save::SaveReader::open(&path)
            .unwrap()
            .take_session()
            .unwrap()
            .0
            .view
    );
    commands
        .send(ClientMessage::ViewRegion {
            min: anchor,
            max: anchor + IVec3::ONE,
        })
        .unwrap();
    app.update();
    assert_ne!(*app.world().resource::<RequestedView>(), tier);
}
