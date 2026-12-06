mod support;
use noumena_release::prepare::{
    PrepareError, run, set_base_package_version, set_workspace_version, validate_next,
};
use std::fs;
use support::{CARGO_TOML, fixture_repo, git, v};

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

#[test]
fn no_tag_prepares_without_tagging() {
    let repo = fixture_repo();
    noumena_release::prepare::run_no_tag(repo.path(), &v("0.0.1")).unwrap();
    assert_eq!(git(repo.path(), &["tag", "--list"]), "");
    assert!(git(repo.path(), &["log", "-1", "--format=%B"]).contains("Signed-off-by:"));
    assert!(
        fs::read_to_string(repo.path().join("CHANGELOG.md"))
            .unwrap()
            .contains("0.0.1")
    );
    assert_eq!(git(repo.path(), &["status", "--porcelain"]), "");
}

#[test]
fn no_tag_commits_excluded_fuzz_lock_with_updated_path_dependency() {
    let repo = fixture_repo();
    let root = repo.path();
    fs::create_dir_all(root.join("fuzz/src")).unwrap();
    fs::write(root.join("fuzz/src/lib.rs"), "").unwrap();
    fs::write(
        root.join("fuzz/Cargo.toml"),
        r#"[workspace]
[package]
name = "fuzz-fixture"
version = "0.0.0"
edition = "2024"
[dependencies]
pkg = { path = "../pkg" }
"#,
    )
    .unwrap();
    let metadata = |locked: bool| {
        let mut cargo = std::process::Command::new("cargo");
        cargo
            .current_dir(root.join("fuzz"))
            .args(["metadata", "--offline", "--format-version=1"]);
        if locked {
            cargo.arg("--locked");
        }
        cargo.output().unwrap().status.success()
    };
    assert!(metadata(false));
    git(root, &["add", "fuzz"]);
    git(root, &["commit", "-qm", "test: add fuzz workspace"]);
    noumena_release::prepare::run_no_tag(root, &v("0.0.1")).unwrap();
    assert!(
        metadata(true),
        "the committed fuzz lock must resolve with --locked"
    );
    assert!(
        git(
            root,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]
        )
        .lines()
        .any(|path| path == "fuzz/Cargo.lock")
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    assert_eq!(git(root, &["tag", "--list"]), "");
}

#[test]
fn no_tag_prepares_pending_release_while_tagging_stays_gated() {
    let repo = fixture_repo();
    let root = repo.path();
    fs::write(
        root.join("docs/versions/v0.0.md"),
        "## Exit checklist\n\n- [ ] human playtest\n",
    )
    .unwrap();
    git(root, &["add", "docs/versions/v0.0.md"]);
    git(root, &["commit", "-qm", "docs: record pending playtest"]);
    let before = git(root, &["rev-parse", "HEAD"]);
    assert!(matches!(run(root, &v("0.0.1")), Err(PrepareError::Gate(_))));
    assert_eq!(git(root, &["rev-parse", "HEAD"]), before);
    assert_eq!(git(root, &["status", "--porcelain"]), "");
    noumena_release::prepare::run_no_tag(root, &v("0.0.1")).unwrap();
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    noumena_release::gate::check_workspace_version(&v("0.0.1"), &manifest).unwrap();
    assert!(
        noumena_release::gate::check_release(&v("0.0.1"), &root.join("docs/versions")).is_err()
    );
    git(root, &["remote", "add", "gitea", "."]);
    assert!(matches!(
        noumena_release::tag::run(root, &v("0.0.1"), "gitea"),
        Err(PrepareError::Gate(_))
    ));
    assert_eq!(git(root, &["tag", "--list"]), "");
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}

#[test]
fn set_base_package_version_preserves_comments_and_formatting() {
    let input = "# shipped base manifest\nid = \"noumena.base\"\n\
        version = \"0.2.0\" # synced on release\napi = { major = 0, minor = 1 }\n\
        [[systems]]\nid = \"noumena.base:plants\"\nphase = \"plants\"\n";
    let updated = set_base_package_version(input, &v("0.3.0")).unwrap();
    assert_eq!(
        updated,
        input.replace("version = \"0.2.0\"", "version = \"0.3.0\"")
    );
}

#[test]
fn no_tag_syncs_and_stages_base_package_manifest() {
    let repo = fixture_repo();
    let root = repo.path();
    let base_manifest = "# shipped base\nid = \"noumena.base\"\nversion = \"0.0.0\"\n";
    fs::create_dir_all(root.join("content/base")).unwrap();
    fs::write(root.join("content/base/package.toml"), base_manifest).unwrap();
    git(root, &["add", "content/base/package.toml"]);
    git(root, &["commit", "-qm", "test: add base package manifest"]);
    noumena_release::prepare::run_no_tag(root, &v("0.0.1")).unwrap();
    let updated = fs::read_to_string(root.join("content/base/package.toml")).unwrap();
    assert_eq!(
        updated,
        base_manifest.replace("version = \"0.0.0\"", "version = \"0.0.1\"")
    );
    assert!(
        git(
            root,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]
        )
        .lines()
        .any(|path| path == "content/base/package.toml")
    );
    assert_eq!(git(root, &["status", "--porcelain"]), "");
}
