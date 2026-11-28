use std::fs;
use std::path::Path;
use std::process::Command;

use noumena_release::prepare::{PrepareError, run, set_workspace_version, validate_next};
use semver::Version;
use tempfile::TempDir;

fn v(s: &str) -> Version {
    Version::parse(s).unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

const CARGO_TOML: &str = "[workspace]\nmembers = [\"pkg\"]\nresolver = \"3\"\n\n\
    [workspace.package]\n# the game version\nversion = \"0.0.0\"\n\n\
    [workspace.dependencies]\nbevy = { version = \"0.20.1\" }\n";

/// A git repo with a minimal workspace, a fully ticked v0.0 doc and a cliff.toml.
fn fixture_repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let files = [
        (
            "Cargo.toml",
            CARGO_TOML.replace("\nbevy = { version = \"0.20.1\" }", ""),
        ),
        (
            "pkg/Cargo.toml",
            "[package]\nname = \"pkg\"\nversion.workspace = true\nedition = \"2024\"\n".into(),
        ),
        ("pkg/src/lib.rs", "pub fn a() {}\n".into()),
        (
            "docs/versions/v0.0.md",
            "## Exit checklist\n\n- [x] done\n".into(),
        ),
        (
            "cliff.toml",
            "[changelog]\nbody = \"{{ version }}\\n\"\n".into(),
        ),
    ];
    for (path, text) in files {
        fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        fs::write(root.join(path), text).unwrap();
    }
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "user.email", "test@example.com"]);
    let lock = Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(root)
        .status();
    assert!(lock.unwrap().success());
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "feat: initial"]);
    dir
}

#[test]
fn next_must_be_greater() {
    assert!(matches!(
        validate_next(&v("0.0.1"), &v("0.0.1")),
        Err(PrepareError::NotNewer { .. })
    ));
    assert!(matches!(
        validate_next(&v("0.0.1"), &v("0.0.0")),
        Err(PrepareError::NotNewer { .. })
    ));
    assert!(validate_next(&v("0.0.1"), &v("0.0.2")).is_ok());
}

#[test]
fn set_workspace_version_rewrites_only_workspace_version() {
    let updated = set_workspace_version(CARGO_TOML, &v("0.0.1")).unwrap();
    assert_eq!(
        updated,
        CARGO_TOML.replace("version = \"0.0.0\"", "version = \"0.0.1\"")
    );
}

#[test]
fn prepare_refuses_dirty_tree() {
    let repo = fixture_repo();
    fs::write(repo.path().join("stray.txt"), "x\n").unwrap();
    assert!(matches!(
        run(repo.path(), &v("0.0.1")),
        Err(PrepareError::DirtyTree)
    ));
}

#[test]
fn prepare_refuses_existing_tag() {
    let repo = fixture_repo();
    git(repo.path(), &["tag", "v0.0.1"]);
    assert!(matches!(
        run(repo.path(), &v("0.0.1")),
        Err(PrepareError::TagExists(_))
    ));
}

#[test]
fn prepare_commits_and_tags() {
    let repo = fixture_repo();
    run(repo.path(), &v("0.0.1")).unwrap();
    let message = git(repo.path(), &["log", "-1", "--format=%B"]);
    assert!(message.starts_with("chore(release): v0.0.1"), "{message}");
    assert!(
        message.contains("Signed-off-by: Test <test@example.com>"),
        "{message}"
    );
    assert_eq!(
        git(repo.path(), &["tag", "--list", "v0.0.1"]).trim(),
        "v0.0.1"
    );
    let changelog = fs::read_to_string(repo.path().join("CHANGELOG.md")).unwrap();
    assert!(changelog.contains("0.0.1"), "{changelog}");
    let manifest = fs::read_to_string(repo.path().join("Cargo.toml")).unwrap();
    assert!(manifest.contains("version = \"0.0.1\""));
    assert_eq!(git(repo.path(), &["status", "--porcelain"]), "");
}
