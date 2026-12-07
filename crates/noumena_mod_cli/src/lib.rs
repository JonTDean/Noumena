//! Authoring project and package distribution for Noumena mods.
pub mod archive;
use std::{fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// A fixed name gives exclusive creation, private access and rollback on a partial write.
fn fresh_directory(path: &Path) -> Result<tempfile::TempDir> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path.file_name().ok_or("expected a new directory name")?;
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    builder
        .prefix(name)
        .rand_bytes(0)
        .tempdir_in(parent)
        .map_err(|e| format!("create {}: {e}", path.display()).into())
}

/// Create an independent Rust mod with its SDK, WIT sources and licence texts.
pub fn new(directory: &Path) -> Result<()> {
    const FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
    let guard = fresh_directory(directory)?;
    for (name, bytes) in FILES {
        let path = directory.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    let _ = guard.keep();
    Ok(())
}
