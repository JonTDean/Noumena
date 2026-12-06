//! Run the public guest lifecycle against the same newly seeded colony used by the server.
use crate::Result;
use noumena_mod_host::{
    package::{Package, PackageSet},
    runtime::{CompiledClientMod, SandboxEngine},
};
use noumena_server::{ServerConfig, build_fresh_server_app_with_packages};
use noumena_sim::{
    ModDiagnostics, ModRuntime, base_packages, run_tick, simulation_error, world_state_hash,
};
use std::path::PathBuf;

pub fn candidate(package: &Package, dependencies: &[PathBuf]) -> Result<PackageSet> {
    Ok(base_packages(&[])?.with_package(package.clone(), dependencies)?)
}

pub fn test(package: &Package, set: PackageSet) -> Result<()> {
    if package.manifest().client.is_none() && package.manifest().server.is_none() {
        return Err("test requires a declared server or client component".into());
    }
    let id = &package.manifest().id;
    let first = run(&set, id)?;
    let second = run(&set, id)?;
    if first != second {
        return Err(format!("{id}: repeated guest lifecycle produced different results").into());
    }
    let (world, state, _) = first.last().unwrap();
    println!("{id} tick=2 world={world:016x} state={state:016x} deterministic");
    Ok(())
}

type Frame = (u64, u64, Vec<Vec<noumena_mod_sdk::schema::Draw>>);

fn run(set: &PackageSet, id: &str) -> Result<Vec<Frame>> {
    let config = ServerConfig {
        seed: 42,
        ..Default::default()
    };
    let mut app = build_fresh_server_app_with_packages(&config, set.clone())?;
    let engine = SandboxEngine::new()?;
    let clients = CompiledClientMod::for_packages(&engine, set)?;
    let mut frames = Vec::new();
    for tick in 0..=2 {
        let world = app.world_mut();
        if tick > 0 && !run_tick(world) {
            return Err(simulation_error(world)
                .unwrap_or("tick refused".into())
                .to_string()
                .into());
        }
        if let Some(fault) = world.resource::<ModDiagnostics>().0.front() {
            return Err(fault.to_string().into());
        }
        let mut draws = Vec::new();
        for (owner, client) in &clients {
            draws.push(
                client
                    .invoke_present(owner, "present", tick, &[], &[])
                    .map_err(|e| e.to_string())?,
            );
        }
        let state = world
            .resource::<ModRuntime>()
            .state()
            .package(id)
            .unwrap_or(&[]);
        let state_hash = xxhash_rust::xxh3::xxh3_64(state);
        frames.push((world_state_hash(world), state_hash, draws));
    }
    Ok(frames)
}
