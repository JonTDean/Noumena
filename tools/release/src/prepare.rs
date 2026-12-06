//! `noumena-release prepare <version>`: bump the workspace version, regenerate the
//! changelog, commit with a DCO sign-off and create the annotated tag. It never pushes.

mod base;
pub mod tag;

pub use base::set_base_package_version;

use std::fmt;
use std::path::Path;
use std::process::Command;

use semver::Version;
use toml_edit::DocumentMut;

use crate::gate::{GateError, check_release};

#[derive(Debug)]
pub enum PrepareError {
    DirtyTree,
    TagExists(String),
    NotMain,
    NotNewer { current: Version, next: Version },
    Gate(GateError),
    Manifest(String),
    Io(std::io::Error),
    Command { command: String, stderr: String },
}

impl fmt::Display for PrepareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DirtyTree => f.write_str("the working tree has uncommitted changes"),
            Self::TagExists(tag) => write!(f, "tag {tag} already exists"),
            Self::NotMain => f.write_str("HEAD must equal the fetched remote main commit"),
            Self::NotNewer { current, next } => {
                write!(f, "{next} is not newer than the current version {current}")
            }
            Self::Gate(e) => write!(f, "release gate: {e}"),
            Self::Manifest(e) => write!(f, "Cargo.toml: {e}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Command { command, stderr } => write!(f, "`{command}` failed: {stderr}"),
        }
    }
}

impl std::error::Error for PrepareError {}

/// `next` must be strictly newer than `current`.
pub fn validate_next(current: &Version, next: &Version) -> Result<(), PrepareError> {
    if next > current {
        Ok(())
    } else {
        Err(PrepareError::NotNewer {
            current: current.clone(),
            next: next.clone(),
        })
    }
}

/// Rewrites `[workspace.package].version` in place, keeping comments and formatting.
pub fn set_workspace_version(cargo_toml: &str, next: &Version) -> Result<String, PrepareError> {
    let mut doc: DocumentMut = cargo_toml
        .parse()
        .map_err(|e| PrepareError::Manifest(format!("{e}")))?;
    let version = doc
        .get_mut("workspace")
        .and_then(|w| w.get_mut("package"))
        .and_then(|p| p.get_mut("version"))
        .and_then(|v| v.as_value_mut())
        .ok_or_else(|| PrepareError::Manifest("no [workspace.package] version".into()))?;
    let decor = version.decor().clone();
    *version = next.to_string().into();
    *version.decor_mut() = decor;
    Ok(doc.to_string())
}

fn current_version(cargo_toml: &str) -> Result<Version, PrepareError> {
    let doc: DocumentMut = cargo_toml
        .parse()
        .map_err(|e| PrepareError::Manifest(format!("{e}")))?;
    let version = doc["workspace"]["package"]["version"].as_str();
    let version = version.ok_or_else(|| PrepareError::Manifest("no workspace version".into()))?;
    Version::parse(version).map_err(|e| PrepareError::Manifest(e.to_string()))
}

fn run_command(repo: &Path, program: &str, args: &[&str]) -> Result<String, PrepareError> {
    let output = Command::new(program)
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(PrepareError::Io)?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|error| PrepareError::Command {
            command: format!("{program} {}", args.join(" ")),
            stderr: format!("command output is not UTF-8: {error}"),
        })
    } else {
        let command = format!("{program} {}", args.join(" "));
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(PrepareError::Command { command, stderr })
    }
}

/// Prepares release `next` in the git repository at `repo`.
pub fn run(repo: &Path, next: &Version) -> Result<(), PrepareError> {
    prepare(repo, next, true)
}

/// Prepares a reviewable release commit without creating a tag.
/// Pending exit-checklist items remain enforced by the later tagging step.
pub fn run_no_tag(repo: &Path, next: &Version) -> Result<(), PrepareError> {
    prepare(repo, next, false)
}

pub(super) fn ensure_clean(repo: &Path) -> Result<(), PrepareError> {
    if !run_command(
        repo,
        "git",
        &["status", "--porcelain", "--untracked-files=all"],
    )?
    .trim()
    .is_empty()
    {
        return Err(PrepareError::DirtyTree);
    }
    Ok(())
}

fn prepare(repo: &Path, next: &Version, create_tag: bool) -> Result<(), PrepareError> {
    ensure_clean(repo)?;
    let tag = format!("v{next}");
    let tag_ref = format!("refs/tags/{tag}");
    if run_command(repo, "git", &["rev-parse", "--quiet", "--verify", &tag_ref]).is_ok() {
        return Err(PrepareError::TagExists(tag));
    }
    let manifest_path = repo.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path).map_err(PrepareError::Io)?;
    validate_next(&current_version(&manifest)?, next)?;
    if let Err(error) = check_release(next, &repo.join("docs/versions"))
        && (create_tag || !matches!(error, GateError::Unchecked { .. }))
    {
        return Err(PrepareError::Gate(error));
    }
    std::fs::write(&manifest_path, set_workspace_version(&manifest, next)?)
        .map_err(PrepareError::Io)?;
    base::sync_base_package(repo, next)?;
    run_command(repo, "cargo", &["update", "--workspace", "--offline"])?;
    if repo.join("fuzz/Cargo.lock").is_file() {
        run_command(
            &repo.join("fuzz"),
            "cargo",
            &["update", "--workspace", "--offline"],
        )?;
        run_command(repo, "git", &["add", "fuzz/Cargo.lock"])?;
    }
    run_command(repo, "git", &["cliff", "--tag", &tag, "-o", "CHANGELOG.md"])?;
    run_command(
        repo,
        "git",
        &["add", "Cargo.toml", "Cargo.lock", "CHANGELOG.md"],
    )?;
    let message = format!("chore(release): {tag}");
    run_command(repo, "git", &["commit", "--signoff", "-m", &message])?;
    if create_tag {
        run_command(
            repo,
            "git",
            &["tag", "--annotate", &tag, "-m", &format!("Noumena {tag}")],
        )?;
        println!("created local tag {tag}; publish with: git push gitea {tag}");
    } else {
        println!("prepared {tag}; merge the release commit before running tag");
    }
    Ok(())
}
