//! Finding the governed roots of a Cargo workspace.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::GovernanceError;

/// Lists the governed roots of every workspace package: the `src`, `tests`, `benches` and
/// `examples` directories that exist. Every package must have `src`.
pub fn discover_roots(workspace_root: &Path) -> Result<Vec<PathBuf>, GovernanceError> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let manifest = workspace_root.join("Cargo.toml");
    let output = Command::new(cargo)
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(&manifest)
        .output()
        .map_err(|e| GovernanceError::Metadata(e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(GovernanceError::Metadata(stderr.trim().to_owned()));
    }
    let json: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| GovernanceError::Metadata(e.to_string()))?;
    let packages = json["packages"].as_array().cloned().unwrap_or_default();
    let mut roots = Vec::new();
    for package in packages {
        let Some(manifest_path) = package["manifest_path"].as_str() else {
            return Err(GovernanceError::Metadata(
                "package without manifest_path".into(),
            ));
        };
        let package_dir = Path::new(manifest_path).parent().unwrap_or(workspace_root);
        let src = package_dir.join("src");
        if !src.is_dir() {
            return Err(GovernanceError::MissingRoot(src));
        }
        for name in ["src", "tests", "benches", "examples"] {
            let dir = package_dir.join(name);
            if dir.is_dir() {
                roots.push(dir);
            }
        }
    }
    roots.sort();
    Ok(roots)
}
