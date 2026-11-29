//! Tag only the reviewed main commit fetched from the selected remote.
use super::{PrepareError, ensure_clean, run_command};
use crate::gate::{GateError, check_release_text, check_workspace_version};
use semver::Version;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
struct FetchedRef<'a> {
    repo: &'a Path,
    name: String,
}
impl Drop for FetchedRef<'_> {
    fn drop(&mut self) {
        let _ = run_command(self.repo, "git", &["update-ref", "-d", &self.name]);
    }
}

/// Fetches only `refs/heads/main` into a private ref and creates one annotated local tag.
/// Gate inputs come from the captured commit. Does not push branches or tags.
pub fn run(repo: &Path, version: &Version, remote: &str) -> Result<(), PrepareError> {
    ensure_clean(repo)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| PrepareError::Manifest(e.to_string()))?
        .as_nanos();
    let fetched = FetchedRef {
        repo,
        name: format!(
            "refs/noumena-release/{}-{nonce}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ),
    };
    let refspec = format!("refs/heads/main:{}", fetched.name);
    run_command(
        repo,
        "git",
        &[
            "fetch",
            "--no-tags",
            "--no-write-fetch-head",
            "--",
            remote,
            &refspec,
        ],
    )?;
    let head = run_command(repo, "git", &["rev-parse", "HEAD"])?;
    let main = run_command(
        repo,
        "git",
        &["rev-parse", &format!("{}^{{commit}}", fetched.name)],
    )?;
    if head.trim() != main.trim() {
        return Err(PrepareError::NotMain);
    }
    let manifest = run_command(
        repo,
        "git",
        &["cat-file", "blob", &format!("{}:Cargo.toml", head.trim())],
    )?;
    check_workspace_version(version, &manifest).map_err(PrepareError::Gate)?;
    let doc = format!("docs/versions/v{}.{}.md", version.major, version.minor);
    let text = run_command(
        repo,
        "git",
        &["cat-file", "blob", &format!("{}:{doc}", head.trim())],
    )
    .map_err(|_| PrepareError::Gate(GateError::MissingDoc(repo.join(&doc))))?;
    check_release_text(version, PathBuf::from(doc), &text).map_err(PrepareError::Gate)?;
    ensure_clean(repo)?;
    let tag = format!("v{version}");
    run_command(
        repo,
        "git",
        &[
            "tag",
            "--annotate",
            &tag,
            head.trim(),
            "-m",
            &format!("Noumena {tag}"),
        ],
    )?;
    println!("created local annotated tag {tag} on fetched {remote}/main");
    Ok(())
}
