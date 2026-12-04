mod support;
use noumena_release::tag;
use support::{fixture_repo, git, v};

#[test]
fn prerelease_gate_requires_a_utf8_blob_in_the_tagged_commit() {
    for directory in [true, false] {
        let repo = fixture_repo();
        let root = repo.path();
        let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            manifest.replace("0.0.0", "0.0.1-alpha.1"),
        )
        .unwrap();
        let doc = root.join("docs/versions/v0.0.md");
        if directory {
            std::fs::remove_file(&doc).unwrap();
            std::fs::create_dir(&doc).unwrap();
            std::fs::write(doc.join("child"), "not a document").unwrap();
        } else {
            std::fs::write(&doc, [0xff, 0xfe]).unwrap();
        }
        git(root, &["add", "Cargo.toml", "docs"]);
        git(root, &["commit", "-m", "test: invalid document"]);
        git(root, &["remote", "add", "gh", "."]);
        assert!(tag::run(root, &v("0.0.1-alpha.1"), "gh").is_err());
        assert_eq!(git(root, &["tag", "--list"]), "");
    }
}
