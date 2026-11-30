use std::fs;
use std::path::Path;

use noumena_release::gate::{
    GateError, REQUIRED_HEADINGS, check_release, check_workspace_version, lint_version_doc,
};
use semver::Version;
use tempfile::TempDir;

fn doc(checklist: &str) -> String {
    let mut text: String = REQUIRED_HEADINGS
        .iter()
        .filter(|h| **h != "## Exit checklist")
        .map(|h| format!("{h}\n\n- [ ] a box outside the checklist\n\n"))
        .collect();
    text.push_str(&format!(
        "## Exit checklist\n\n{checklist}\n## Notes\n\n- [ ] after\n"
    ));
    text
}

fn versions_dir(files: &[(&str, String)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for (name, text) in files {
        fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

fn check(version: &str, dir: &Path) -> Result<(), GateError> {
    check_release(&Version::parse(version).unwrap(), dir)
}

#[test]
fn missing_doc_fails() {
    let dir = versions_dir(&[]);
    match check("0.0.1", dir.path()) {
        Err(GateError::MissingDoc(p)) => assert_eq!(p, dir.path().join("v0.0.md")),
        other => panic!("expected MissingDoc, got {other:?}"),
    }
}

#[test]
fn prerelease_with_unchecked_items_passes() {
    let dir = versions_dir(&[("v0.0.md", doc("- [ ] not done\n"))]);
    assert!(check("0.0.1-alpha.1", dir.path()).is_ok());
}

#[test]
fn release_with_unchecked_items_fails_listing_them() {
    let dir = versions_dir(&[("v0.0.md", doc("- [x] done\n- [ ] first\n- [ ] second\n"))]);
    match check("0.0.1", dir.path()) {
        Err(GateError::Unchecked { items, .. }) => {
            assert_eq!(
                items,
                vec!["- [ ] first".to_owned(), "- [ ] second".to_owned()]
            );
        }
        other => panic!("expected Unchecked, got {other:?}"),
    }
}

#[test]
fn release_with_all_checked_passes() {
    let dir = versions_dir(&[("v0.0.md", doc("- [x] one\n- [X] two\n"))]);
    assert!(check("0.0.1", dir.path()).is_ok());
}

#[test]
fn missing_checklist_heading_fails() {
    let dir = versions_dir(&[("v0.0.md", "## Status\n\nplanned\n".to_owned())]);
    assert!(matches!(
        check("0.0.1", dir.path()),
        Err(GateError::MissingChecklist(_))
    ));
}

#[test]
fn checkboxes_outside_exit_checklist_are_ignored() {
    let dir = versions_dir(&[("v0.0.md", doc("- [x] only box\n"))]);
    assert!(check("0.0.1", dir.path()).is_ok());
}

#[test]
fn indented_unchecked_items_count() {
    let dir = versions_dir(&[("v0.0.md", doc("- [x] parent\n  - [ ] child\n"))]);
    match check("0.0.1", dir.path()) {
        Err(GateError::Unchecked { items, .. }) => {
            assert_eq!(items, vec!["- [ ] child".to_owned()])
        }
        other => panic!("expected Unchecked, got {other:?}"),
    }
}

#[test]
fn patch_release_reads_minor_doc() {
    let dir = versions_dir(&[("v0.1.md", doc("- [x] done\n"))]);
    assert!(check("0.1.3", dir.path()).is_ok());
}

#[test]
fn doc_missing_template_heading_is_reported() {
    let text = doc("- [x] done\n").replace("## Risks and open questions\n", "");
    assert_eq!(lint_version_doc(&text), vec!["## Risks and open questions"]);
    assert_eq!(lint_version_doc(&doc("")), Vec::<&str>::new());
}

#[test]
fn tag_must_match_workspace_version() {
    let manifest = "[workspace.package]\n# the game version\nversion = \"0.0.1\"\n";
    assert!(check_workspace_version(&Version::parse("0.0.1").unwrap(), manifest).is_ok());
    match check_workspace_version(&Version::parse("0.0.2").unwrap(), manifest) {
        Err(GateError::VersionMismatch { workspace, .. }) => assert_eq!(workspace, "0.0.1"),
        other => panic!("expected VersionMismatch, got {other:?}"),
    }
}

#[test]
fn tag_matching_includes_prerelease_and_build_metadata() {
    for version in ["0.2.0", "0.2.0-beta.1", "0.2.0-rc.1+build.7"] {
        let manifest = format!("[workspace.package]\nversion = \"{version}\"\n");
        assert!(check_workspace_version(&Version::parse(version).unwrap(), &manifest).is_ok());
        for mismatch in ["0.2.1", "0.2.0-beta.2", "0.2.0-rc.1+build.8"] {
            assert!(matches!(
                check_workspace_version(&Version::parse(mismatch).unwrap(), &manifest),
                Err(GateError::VersionMismatch { .. })
            ));
        }
    }
}
