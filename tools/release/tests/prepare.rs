mod support;
use noumena_release::prepare::{PrepareError, run, set_workspace_version, validate_next};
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
