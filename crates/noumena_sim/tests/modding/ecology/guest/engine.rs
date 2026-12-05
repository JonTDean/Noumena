//! The engine's own failure, here a guest's store failing to set up as the host running out
//! of memory would, is no mod's fault: it fails the install or the tick as a host panic does,
//! so nothing of it is recorded as a fault or kept.
use super::super::ecology_app;
use super::{roots, wat};
use crate::fixtures::Inert;
use crate::ticks;
use bevy_app::App;
use noumena_mod_host::package::PackageSet;
use noumena_mod_host::runtime::{
    CompiledMod, NativeRule, PackageRule, PhaseKind, Runtime, SandboxEngine, StoreOptions,
};
use noumena_sim::install_mods;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

/// Installs the base package, its rules inert, and `t.m` as an idle guest whose store fails to
/// set up in `failing`.
fn install(app: &mut App, failing: PhaseKind) {
    let dir = tempfile::tempdir().expect("temp dir");
    let set = PackageSet::load(&roots(dir.path(), Some(wat::idle()))).expect("valid package set");
    let engine = SandboxEngine::new().expect("sandbox engine");
    let options = StoreOptions {
        fail_setup: Some(failing),
        ..StoreOptions::default()
    };
    let guest = CompiledMod::compile(&engine, &wat::idle()).expect("compiled guest");
    let rules = vec![
        (
            "noumena.base".to_owned(),
            PackageRule::Native(Box::new(Inert) as NativeRule),
        ),
        (
            "t.m".to_owned(),
            PackageRule::guest(&guest.with_options(options)).expect("guest"),
        ),
    ];
    let systems = (set.systems().iter())
        .map(|id| (id.clone(), set.system(id).expect("scheduled system").phase))
        .collect();
    let runtime = Runtime::new(rules, systems).expect("runtime");
    let faults = install_mods(app.world_mut(), runtime, Arc::new(set)).expect("installed");
    assert!(faults.is_empty(), "{faults:?}");
}

/// What `run` panicked with.
fn panicked(run: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(run)).expect_err("a panic");
    let text = payload.downcast_ref::<String>().cloned();
    text.unwrap_or_else(|| format!("{:?}", payload.downcast_ref::<&str>()))
}

#[test]
fn an_engine_error_initializing_mods_fails_the_install_as_a_host_panic_does() {
    let mut app = ecology_app();
    let text = panicked(|| install(&mut app, PhaseKind::Initialize));
    let expected = "engine error initializing mods for tick 0";
    assert!(text.starts_with(expected), "{text}");
}

#[test]
fn an_engine_error_planning_or_running_mods_fails_the_tick_as_a_host_panic_does() {
    for (failing, doing) in [
        (PhaseKind::Plan, "planning"),
        (PhaseKind::RunSystem, "running"),
    ] {
        let mut app = ecology_app();
        install(&mut app, failing);
        let text = panicked(|| ticks(&mut app, 1));
        let expected = format!("engine error {doing} mods for tick 1");
        assert!(text.starts_with(&expected), "{text}");
    }
}
