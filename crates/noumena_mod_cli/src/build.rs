use crate::Result;
use clap::ValueEnum;
use noumena_mod_host::{
    package::Manifest,
    runtime::{CompiledClientMod, CompiledMod, SandboxEngine},
};
use serde_json::Value;
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Copy, ValueEnum)]
pub enum World {
    Server,
    Client,
}

pub fn build(project: &Path, requested: Option<World>) -> Result<()> {
    let manifest = Manifest::parse(&fs::read(project.join("package.toml"))?)?;
    let world = match (requested, &manifest.server, &manifest.client) {
        (Some(world), _, _) => world,
        (None, Some(_), None) => World::Server,
        (None, None, Some(_)) => World::Client,
        _ => return Err("select a declared --world server or client".into()),
    };
    let name = match world {
        World::Server => manifest.server,
        World::Client => manifest.client,
    }
    .ok_or("selected component is missing from package.toml")?;
    let dest = component_path(project, &name)?;
    let core = fs::read(compile(project)?)?;
    let bytes = wit_component::ComponentEncoder::default()
        .module(&core)?
        .validate(true)
        .encode()?;
    let engine = SandboxEngine::new()?;
    match world {
        World::Server => {
            CompiledMod::compile(&engine, &bytes)?;
        }
        World::Client => {
            CompiledClientMod::compile(&engine, &bytes)?;
        }
    }
    let mut temp = tempfile::NamedTempFile::new_in(dest.parent().unwrap())?;
    temp.write_all(&bytes)?;
    temp.persist(&dest)?;
    println!("built {}", dest.display());
    Ok(())
}

fn component_path(root: &Path, name: &str) -> Result<PathBuf> {
    if name
        .split('/')
        .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', ':', '\0']))
    {
        return Err(format!("invalid component path {name}").into());
    }
    let dest = root.join(name);
    let mut parent = root.to_owned();
    for part in Path::new(name).parent().unwrap() {
        parent.push(part);
        match fs::symlink_metadata(&parent) {
            Ok(info) if info.is_dir() => (),
            Ok(_) => return Err(format!("expected directory {}", parent.display()).into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::create_dir(&parent)?,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(dest)
}

fn compile(project: &Path) -> Result<PathBuf> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut child = Command::new(&cargo)
        .current_dir(project)
        .args([
            "build",
            "--lib",
            "--release",
            "--target",
            "wasm32-unknown-unknown",
            "--message-format=json-render-diagnostics",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("start {cargo:?}: {e}"))?;
    let mut artifact = None;
    let stream = BufReader::new(child.stdout.take().unwrap());
    for line in stream.lines() {
        let message: Value = serde_json::from_str(&line?)?;
        if message["reason"] == "compiler-artifact"
            && message["target"]["crate_types"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "cdylib"))
            && let Some(files) = message["filenames"].as_array()
        {
            for file in files
                .iter()
                .filter_map(Value::as_str)
                .filter(|p| p.ends_with(".wasm"))
            {
                if artifact.replace(PathBuf::from(file)).is_some() {
                    return Err("multiple Wasm cdylibs; build a single guest per project".into());
                }
            }
        }
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("cargo build failed with {status}").into());
    }
    artifact.ok_or_else(|| "cargo did not produce a Wasm cdylib".into())
}
