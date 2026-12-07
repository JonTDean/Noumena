//! Synchronizes the shipped base data package manifest with the workspace release version.

use std::path::Path;

use semver::Version;
use toml_edit::DocumentMut;

use super::{PrepareError, run_command};

pub(super) const BASE_PACKAGE_MANIFEST: &str = "content/base/package.toml";

/// Rewrites the top-level `version` field in `content/base/package.toml`, keeping comments
/// and formatting.
pub fn set_base_package_version(
    package_toml: &str,
    next: &Version,
) -> Result<String, PrepareError> {
    let mut doc: DocumentMut = package_toml
        .parse()
        .map_err(|e| PrepareError::Manifest(format!("{BASE_PACKAGE_MANIFEST}: {e}")))?;
    let version = doc
        .get_mut("version")
        .and_then(|v| v.as_value_mut())
        .filter(|v| v.is_str())
        .ok_or_else(|| {
            PrepareError::Manifest(format!(
                "{BASE_PACKAGE_MANIFEST}: no top-level string version"
            ))
        })?;
    let decor = version.decor().clone();
    *version = next.to_string().into();
    *version.decor_mut() = decor;
    Ok(doc.to_string())
}

pub(super) fn sync_base_package(repo: &Path, next: &Version) -> Result<(), PrepareError> {
    let manifest_path = repo.join(BASE_PACKAGE_MANIFEST);
    if !manifest_path.is_file() {
        return Ok(());
    }
    let manifest = std::fs::read_to_string(&manifest_path).map_err(PrepareError::Io)?;
    std::fs::write(&manifest_path, set_base_package_version(&manifest, next)?)
        .map_err(PrepareError::Io)?;
    run_command(repo, "git", &["add", BASE_PACKAGE_MANIFEST])?;
    Ok(())
}
