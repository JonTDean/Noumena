use crate::scenario::ScenarioError;
use bevy_app::App;
use noumena_core::StateHasher;
use noumena_mod_host::package::PackageSet;
use noumena_mod_sdk::ComponentId;
use noumena_save::mods::Row;
use noumena_server::{ServerConfig, build_fresh_server_app_with_packages};
use noumena_sim::{
    ModRuntime, ModStorage, TickPacing,
    ecology::{EcologyState, persistence},
};
use std::path::Path;

pub(super) fn build(
    root: &Path,
    backend: &str,
    mods: bool,
) -> Result<(App, ComponentId), ScenarioError> {
    if !matches!(backend, "native" | "wasm") {
        return Err("unknown base backend".into());
    }
    let mut paths = vec![root.join(backend)];
    if mods {
        paths.extend(["census", "herd", "payroll"].map(|name| root.join(name)));
    }
    let set = PackageSet::load(&paths)?;
    let config = ServerConfig {
        seed: 0,
        pacing: TickPacing::Unlimited,
        ..Default::default()
    };
    let mut app = build_fresh_server_app_with_packages(&config, set)?;
    let world = app.world_mut();
    let registry = world.resource::<ModRuntime>().packages().registry().clone();
    let pawn = ComponentId(
        registry
            .id("noumena.base:synthetic_pawn")
            .ok_or("missing pawn schema")?,
    );
    let mut storage = world.resource_mut::<ModStorage>();
    let store = &mut storage.components;
    let last = store.last_entity_id();
    store.advance_last_id(last + 1000)?;
    let rows = (1..=1000u64)
        .map(|rank| Row {
            component: pawn.0,
            entity: last + rank,
            payload: rank.to_le_bytes().to_vec(),
        })
        .collect();
    store.restore_rows(&registry, rows, &Default::default())?;
    world
        .resource_mut::<EcologyState>()
        .reserve_through(last + 1000);
    app.finish();
    app.cleanup();
    Ok((app, pawn))
}

pub(super) fn ecology_hash(app: &App) -> Result<String, ScenarioError> {
    let world = app.world();
    let snapshot = persistence::snapshot(world.resource(), world.resource(), *world.resource())?;
    let mut hash = StateHasher::new();
    hash.write_bytes(&serde_json::to_vec(&snapshot)?);
    Ok(format!("{:016x}", hash.finish()))
}

pub(super) fn receipts(
    app: &App,
    pawn: ComponentId,
    tick: u64,
) -> Result<[[u64; 4]; 3], ScenarioError> {
    let world = app.world();
    let state = world.resource::<ModRuntime>().state();
    let store = &world.resource::<ModStorage>().components;
    let first = store.records(pawn).next().ok_or("missing payroll pawn")?.1;
    let balance = u64::from_le_bytes(first.try_into()?);
    let herd = world
        .resource::<EcologyState>()
        .animals()
        .iter()
        .take(64)
        .map(|(id, animal)| id + u64::from(animal.age_ticks))
        .sum();
    let totals = [500_500 + tick - 1, herd, tick + 1];
    if balance != tick + 1 {
        return Err(format!("payroll mutation at {tick}: {balance}").into());
    }
    let mut receipts = [[0; 4]; 3];
    for (i, ((name, count, width), total)) in
        [("census", 1000, 8), ("herd", 64, 61), ("payroll", 1, 8)]
            .into_iter()
            .zip(totals)
            .enumerate()
    {
        let bytes = state
            .package(&format!("spike.{name}"))
            .ok_or("missing guest")?;
        let expected = [tick, count, 16 + count * (12 + width), total];
        let actual: Vec<_> = bytes
            .get(4..)
            .ok_or("missing guest receipt")?
            .as_chunks::<8>()
            .0
            .iter()
            .map(|v| u64::from_le_bytes(*v))
            .collect();
        if bytes.len() != 36 || actual != expected {
            return Err(
                format!("{name} at {tick}: expected {expected:?}, received {actual:?}").into(),
            );
        }
        receipts[i] = actual.try_into().expect("validated receipt length");
    }
    Ok(receipts)
}
