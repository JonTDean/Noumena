mod output;

use crate::Result;
use clap::ValueEnum;
use noumena_mod_host::{
    package::Manifest,
    runtime::{CompiledClientMod, CompiledMod, SandboxEngine},
};
use serde_json::Value;
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Copy, ValueEnum)]
pub enum World {
    Server,
    Client,
}

pub fn build(project: &Path, requested: Option<World>, guest_manifest: &Path) -> Result<()> {
    let manifest = Manifest::parse(&fs::read(project.join("package.toml"))?)?;
    let world = match (requested, &manifest.server, &manifest.client) {
        (Some(world), _, _) => world,
        (None, Some(_), None) => World::Server,
        (None, None, Some(_)) => World::Client,
        _ => return Err("select a declared --world server or client".into()),
    };
    let (name, other) = match world {
        World::Server => (&manifest.server, &manifest.client),
        World::Client => (&manifest.client, &manifest.server),
    };
    let name = name
        .as_deref()
        .ok_or("selected component is missing from package.toml")?;
    let inputs = std::iter::once("package.toml")
        .chain(
            manifest
                .data
                .iter()
                .chain(&manifest.assets)
                .map(String::as_str),
        )
        .chain(other.as_deref());
    let dest = output::component_path(project, name, inputs.clone())?;
    let core = fs::read(compile(&project.join(guest_manifest))?)?;
    let bytes = wit_component::ComponentEncoder::default()
        .module(&core)?
        .validate(true)
        .encode()?;
    let engine = SandboxEngine::new()?;
    world.admit(&engine, &bytes)?;
    output::install(
        &dest,
        &bytes,
        &engine,
        world,
        inputs.map(|input| project.join(input)),
    )?;
    println!("built {}", dest.display());
    Ok(())
}

impl World {
    fn admit(self, engine: &SandboxEngine, bytes: &[u8]) -> Result<()> {
        match self {
            Self::Server => {
                CompiledMod::compile(engine, bytes)?;
            }
            Self::Client => {
                CompiledClientMod::compile(engine, bytes)?;
            }
        }
        Ok(())
    }
}

fn compile(manifest: &Path) -> Result<PathBuf> {
    let manifest = manifest
        .canonicalize()
        .map_err(|e| format!("guest manifest {}: {e}", manifest.display()))?;
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let target = guest_target(&cargo, &manifest)?;
    let built = Command::new(&cargo)
        .current_dir(manifest.parent().unwrap())
        .args([
            "build",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--message-format=json-render-diagnostics",
            "--manifest-path",
        ])
        .arg(&manifest)
        .arg("--target-dir")
        .arg(target)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("start {cargo:?}: {e}"))?;
    if !built.status.success() {
        return Err(format!("cargo build failed with {}", built.status).into());
    }
    let messages = serde_json::Deserializer::from_slice(&built.stdout).into_iter::<Value>();
    for message in messages {
        let message = message?;
        if message["reason"] == "compiler-artifact"
            && message["manifest_path"]
                .as_str()
                .is_some_and(|p| Path::new(p).canonicalize().ok().as_ref() == Some(&manifest))
            && message["target"]["crate_types"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "cdylib"))
            && let Some(path) = message["filenames"].as_array().and_then(|files| {
                files
                    .iter()
                    .filter_map(Value::as_str)
                    .find(|p| p.ends_with(".wasm"))
            })
        {
            return Ok(path.into());
        }
    }
    Err(format!(
        "cargo did not produce a Wasm cdylib for {}",
        manifest.display()
    )
    .into())
}

// Cargo can reuse a same-named path package's stale cdylib when independent workspaces share
// a target root. Give each guest manifest a stable subdirectory of Cargo's configured cache.
fn guest_target(cargo: &OsStr, manifest: &Path) -> Result<PathBuf> {
    let metadata = Command::new(cargo)
        .current_dir(manifest.parent().unwrap())
        .args([
            "metadata",
            "--no-deps",
            "--format-version=1",
            "--manifest-path",
        ])
        .arg(manifest)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("start {cargo:?}: {e}"))?;
    if !metadata.status.success() {
        return Err(format!("cargo metadata failed with {}", metadata.status).into());
    }
    let metadata: Value = serde_json::from_slice(&metadata.stdout)?;
    let target = metadata["target_directory"]
        .as_str()
        .ok_or("missing Cargo target directory")?;
    let key = xxhash_rust::xxh3::xxh3_64(manifest.as_os_str().as_encoded_bytes());
    Ok(Path::new(target)
        .join("noumena-mod")
        .join(format!("{key:016x}")))
}
