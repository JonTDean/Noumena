use super::{Result, World};
use noumena_mod_host::{
    package::Manifest,
    runtime::{MAX_COMPONENT_BYTES, SandboxEngine},
};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

fn comparable(name: &str) -> PathBuf {
    if cfg!(any(windows, target_os = "macos")) {
        PathBuf::from(name.to_lowercase())
    } else {
        PathBuf::from(name)
    }
}

pub(super) fn component_path(
    root: &Path,
    name: &str,
    manifest: &Manifest,
    other: Option<&str>,
) -> Result<PathBuf> {
    if name
        .split('/')
        .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', ':', '\0']))
    {
        return Err(format!("invalid component path {name}").into());
    }
    let inputs = std::iter::once("package.toml")
        .chain(
            manifest
                .data
                .iter()
                .chain(&manifest.assets)
                .map(String::as_str),
        )
        .chain(other);
    let output = comparable(name);
    for input in inputs {
        let input = comparable(input);
        if output.starts_with(&input) || input.starts_with(&output) {
            return Err(format!(
                "component output {name} conflicts with package input or component {}",
                input.display()
            )
            .into());
        }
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

pub(super) fn install(
    dest: &Path,
    bytes: &[u8],
    engine: &SandboxEngine,
    world: World,
) -> Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(dest.parent().unwrap())?;
    temp.write_all(bytes)?;
    // Claim a new path exclusively. Rebuilds must first admit the file currently there.
    let temp = match temp.persist_noclobber(dest) {
        Ok(_) => return Ok(()),
        Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => e.file,
        Err(e) => return Err(e.into()),
    };
    let refusal = || {
        format!(
            "refusing to replace {}: expected an existing guest component",
            dest.display()
        )
    };
    let info = fs::symlink_metadata(dest)?;
    if !info.is_file() || info.len() > MAX_COMPONENT_BYTES as u64 {
        return Err(refusal().into());
    }
    let mut original = Vec::new();
    fs::File::open(dest)?
        .take(MAX_COMPONENT_BYTES as u64 + 1)
        .read_to_end(&mut original)?;
    world.admit(engine, &original).map_err(|_| refusal())?;
    temp.persist(dest)?;
    Ok(())
}
