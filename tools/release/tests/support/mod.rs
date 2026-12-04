use std::fs;
use std::path::Path;
use std::process::Command;

use semver::Version;
use tempfile::TempDir;

pub fn v(s: &str) -> Version {
    Version::parse(s).unwrap()
}

pub fn git(dir: &Path, args: &[&str]) -> String {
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

pub const CARGO_TOML: &str = "[workspace]\nmembers = [\"pkg\"]\nresolver = \"3\"\n\n\
    [workspace.package]\n# the game version\nversion = \"0.0.0\"\n\n\
    [workspace.dependencies]\nbevy = { version = \"0.20.1\" }\n";

/// A git repo with a minimal workspace, a fully ticked v0.0 doc and a cliff.toml.
pub fn fixture_repo() -> TempDir {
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
