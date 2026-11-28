use std::fs;
use std::path::{Path, PathBuf};

use noumena_governance::tree::{
    GovernanceError, Limits, Violation, ViolationKind, check_roots, discover_roots,
};
use tempfile::TempDir;

fn write(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn check(root: &Path) -> Vec<Violation> {
    check_roots(&[root.to_path_buf()], &Limits::default()).unwrap()
}

fn lines(n: usize) -> String {
    "let x = 1;\n".repeat(n)
}

#[test]
fn compliant_tree_has_no_violations() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "lib.rs", "fn a() {}\n");
    for sub in ["one", "two", "three"] {
        write(dir.path(), &format!("{sub}/a.rs"), "fn a() {}\n");
    }
    assert_eq!(check(dir.path()), vec![]);
}

#[test]
fn four_files_ok_five_files_violation() {
    let dir = TempDir::new().unwrap();
    for f in ["a", "b", "c", "d"] {
        write(dir.path(), &format!("{f}.rs"), "fn a() {}\n");
    }
    assert_eq!(check(dir.path()), vec![]);
    write(dir.path(), "e.rs", "fn a() {}\n");
    let expected = Violation {
        path: dir.path().to_path_buf(),
        kind: ViolationKind::TooManyFiles,
        measured: 5,
        allowed: 1..=4,
    };
    assert_eq!(check(dir.path()), vec![expected]);
}

#[test]
fn three_dirs_ok_four_dirs_violation() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "lib.rs", "fn a() {}\n");
    for sub in ["a", "b", "c"] {
        write(dir.path(), &format!("{sub}/x.rs"), "fn a() {}\n");
    }
    assert_eq!(check(dir.path()), vec![]);
    write(dir.path(), "d/x.rs", "fn a() {}\n");
    let v = check(dir.path());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].kind, ViolationKind::TooManyChildDirs);
    assert_eq!((v[0].measured, v[0].allowed.clone()), (4, 0..=3));
}

#[test]
fn dir_with_only_subdirs_needs_a_file() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "inner/x.rs", "fn a() {}\n");
    let v = check(dir.path());
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].path, dir.path());
    assert_eq!(v[0].kind, ViolationKind::TooFewFiles);
    assert_eq!((v[0].measured, v[0].allowed.clone()), (0, 1..=4));
}

#[test]
fn data_only_directory_is_outside_boundary() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "lib.rs", "fn a() {}\n");
    for sub in ["a", "b", "c"] {
        write(dir.path(), &format!("{sub}/x.rs"), "fn a() {}\n");
    }
    write(dir.path(), "fixtures/x.ron", "()\n");
    write(dir.path(), "fixtures/y.txt", "hi\n");
    assert_eq!(check(dir.path()), vec![]);
}

#[test]
fn non_rs_files_are_not_counted() {
    let dir = TempDir::new().unwrap();
    for f in ["a", "b", "c", "d"] {
        write(dir.path(), &format!("{f}.rs"), "fn a() {}\n");
    }
    write(dir.path(), "a.wit", "package x;\n");
    write(dir.path(), "b.md", "# hi\n");
    assert_eq!(check(dir.path()), vec![]);
}

#[test]
fn sloc_200_ok_201_violation() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "big.rs", &lines(200));
    assert_eq!(check(dir.path()), vec![]);
    write(dir.path(), "big.rs", &lines(201));
    let expected = Violation {
        path: dir.path().join("big.rs"),
        kind: ViolationKind::TooManySloc,
        measured: 201,
        allowed: 0..=200,
    };
    assert_eq!(check(dir.path()), vec![expected]);
}

#[test]
fn all_violations_reported_sorted() {
    let dir = TempDir::new().unwrap();
    write(dir.path(), "lib.rs", "fn a() {}\n");
    write(dir.path(), "b/big.rs", &lines(201));
    write(dir.path(), "a/big.rs", &lines(201));
    let paths: Vec<PathBuf> = check(dir.path()).into_iter().map(|v| v.path).collect();
    assert_eq!(
        paths,
        vec![dir.path().join("a/big.rs"), dir.path().join("b/big.rs")]
    );
}

#[test]
fn missing_root_fails_closed() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("nope");
    match check_roots(std::slice::from_ref(&missing), &Limits::default()) {
        Err(GovernanceError::MissingRoot(p)) => assert_eq!(p, missing),
        other => panic!("expected MissingRoot, got {other:?}"),
    }
}

#[test]
fn violation_display_format() {
    let v = Violation {
        path: PathBuf::from("crates/x"),
        kind: ViolationKind::TooManyFiles,
        measured: 5,
        allowed: 1..=4,
    };
    assert_eq!(
        v.to_string(),
        "crates/x: too many source files: 5 (allowed 1..=4)"
    );
}

fn fixture_workspace(dir: &Path, with_src: bool) {
    write(
        dir,
        "Cargo.toml",
        "[workspace]\nmembers = [\"pkg\"]\nresolver = \"3\"\n",
    );
    let manifest = "[package]\nname = \"pkg\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    write(dir, "pkg/Cargo.toml", manifest);
    write(dir, "pkg/tests/t.rs", "#[test]\nfn t() {}\n");
    if with_src {
        write(dir, "pkg/src/lib.rs", "pub fn a() {}\n");
    } else {
        let lib = "[lib]\npath = \"lib.rs\"\n";
        write(dir, "pkg/Cargo.toml", &format!("{manifest}{lib}"));
        write(dir, "pkg/lib.rs", "pub fn a() {}\n");
    }
}

#[test]
fn discover_roots_lists_existing_standard_dirs() {
    let dir = TempDir::new().unwrap();
    fixture_workspace(dir.path(), true);
    let root = dir.path().canonicalize().unwrap();
    let roots = discover_roots(&root).unwrap();
    assert_eq!(roots, vec![root.join("pkg/src"), root.join("pkg/tests")]);
}

#[test]
fn discover_roots_package_without_src_fails() {
    let dir = TempDir::new().unwrap();
    fixture_workspace(dir.path(), false);
    let root = dir.path().canonicalize().unwrap();
    match discover_roots(&root) {
        Err(GovernanceError::MissingRoot(p)) => assert_eq!(p, root.join("pkg/src")),
        other => panic!("expected MissingRoot, got {other:?}"),
    }
}
