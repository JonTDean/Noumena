mod support;
use noumena_release::tag;
use support::{fixture_repo, git, v};

#[test]
fn tag_refuses_when_head_is_not_main() {
    let repo = fixture_repo();
    git(repo.path(), &["remote", "add", "gh", "."]);
    git(repo.path(), &["switch", "-c", "feature"]);
    git(
        repo.path(),
        &["commit", "--allow-empty", "-m", "feat: unmerged"],
    );
    assert!(
        tag::run(repo.path(), &v("0.0.0"), "gh")
            .unwrap_err()
            .to_string()
            .contains("main")
    );
    assert_eq!(git(repo.path(), &["tag", "--list"]), "");
}

#[test]
fn tag_refuses_version_mismatch() {
    let repo = fixture_repo();
    git(repo.path(), &["remote", "add", "gh", "."]);
    assert!(
        tag::run(repo.path(), &v("0.0.1"), "gh")
            .unwrap_err()
            .to_string()
            .contains("workspace version")
    );
    assert_eq!(git(repo.path(), &["tag", "--list"]), "");
}

#[test]
fn tag_creates_annotated_tag_on_head() {
    let repo = fixture_repo();
    git(repo.path(), &["remote", "add", "gh", "."]);
    tag::run(repo.path(), &v("0.0.0"), "gh").unwrap();
    assert_eq!(
        git(repo.path(), &["cat-file", "-t", "v0.0.0"]).trim(),
        "tag"
    );
    assert_eq!(
        git(repo.path(), &["rev-parse", "v0.0.0^{}"]),
        git(repo.path(), &["rev-parse", "HEAD"])
    );
}

#[test]
fn tag_refuses_dirty_tree_and_failed_fetch() {
    let repo = fixture_repo();
    git(repo.path(), &["remote", "add", "gh", "."]);
    git(repo.path(), &["config", "status.showUntrackedFiles", "no"]);
    std::fs::write(repo.path().join("uncommitted"), "x").unwrap();
    assert!(
        tag::run(repo.path(), &v("0.0.0"), "gh")
            .unwrap_err()
            .to_string()
            .contains("uncommitted")
    );
    std::fs::remove_file(repo.path().join("uncommitted")).unwrap();
    assert!(tag::run(repo.path(), &v("0.0.0"), "missing-remote").is_err());
    assert_eq!(git(repo.path(), &["tag", "--list"]), "");
}

#[test]
fn a_tag_named_main_cannot_substitute_for_the_remote_branch() {
    let repo = fixture_repo();
    git(repo.path(), &["branch", "-m", "feature"]);
    git(repo.path(), &["tag", "main"]);
    git(repo.path(), &["remote", "add", "gh", "."]);
    assert!(tag::run(repo.path(), &v("0.0.0"), "gh").is_err());
    assert_eq!(git(repo.path(), &["tag", "--list", "v0.0.0"]), "");
}

#[cfg(unix)]
#[test]
fn validation_uses_committed_content_despite_edits_during_fetch() {
    use std::os::unix::fs::PermissionsExt;
    let repo = fixture_repo();
    let script_dir = tempfile::tempdir().unwrap();
    let script = script_dir.path().join("upload-pack");
    // Git runs this local upload helper from repo, while no real network is used.
    std::fs::write(
        &script,
        "#!/bin/sh\nsed -i 's/0.0.0/0.0.1/g' Cargo.toml\nexec git-upload-pack \"$@\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700)).unwrap();
    git(repo.path(), &["remote", "add", "gh", "."]);
    git(
        repo.path(),
        &["config", "remote.gh.uploadpack", script.to_str().unwrap()],
    );
    assert!(
        tag::run(repo.path(), &v("0.0.1"), "gh")
            .unwrap_err()
            .to_string()
            .contains("workspace version")
    );
    assert_eq!(git(repo.path(), &["tag", "--list"]), "");
}

#[test]
fn selected_fetch_does_not_use_or_overwrite_shared_fetch_head() {
    let repo = fixture_repo();
    git(repo.path(), &["remote", "add", "gh", "."]);
    git(repo.path(), &["switch", "-c", "other"]);
    git(
        repo.path(),
        &["commit", "--allow-empty", "-m", "feat: other"],
    );
    git(repo.path(), &["switch", "main"]);
    git(repo.path(), &["fetch", "--no-tags", ".", "other"]);
    let previous = git(repo.path(), &["rev-parse", "FETCH_HEAD"]);
    tag::run(repo.path(), &v("0.0.0"), "gh").unwrap();
    assert_eq!(git(repo.path(), &["rev-parse", "FETCH_HEAD"]), previous);
    assert_eq!(
        git(repo.path(), &["for-each-ref", "refs/noumena-release"]),
        ""
    );
}
