use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn command(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_noumena-mod"))
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn success(cwd: &Path, args: &[&str]) -> String {
    let output = command(cwd, args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn archives_replay_the_compiled_guest_state_with_no_project_or_sources() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    success(root, &["new", "guest project"]);
    success(root, &["build", "guest project"]);
    for dest in ["first.tar", "again.tar"] {
        success(root, &["package", "guest project", "--output", dest]);
    }
    assert_eq!(
        fs::read(root.join("first.tar")).unwrap(),
        fs::read(root.join("again.tar")).unwrap()
    );
    assert!(
        !command(root, &["package", "guest project", "--output", "first.tar"])
            .status
            .success()
    );
    let mut tar = tar::Archive::new(fs::File::open(root.join("first.tar")).unwrap());
    let expected = ["creature.toml", "package.toml", "rule.wasm"];
    let names: Vec<_> = tar
        .entries()
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            assert_eq!(entry.header().mode().unwrap(), 0o644);
            assert_eq!(entry.header().mtime().unwrap(), 0);
            entry.path().unwrap().into_owned()
        })
        .collect();
    assert!(names.iter().map(|p| p.to_str().unwrap()).eq(expected));
    let unpacked = root.join("detached package");
    tar::Archive::new(fs::File::open(root.join("first.tar")).unwrap())
        .unpack(&unpacked)
        .unwrap();
    let packed = success(root, &["test", "first.tar"]);
    let state = xxhash_rust::xxh3::xxh3_64(&2u64.to_le_bytes());
    assert!(
        packed.contains(&format!("state={state:016x} deterministic")),
        "{packed}"
    );
    assert_eq!(packed, success(root, &["test", "detached package"]));
}

fn project(root: &Path, name: &str, files: &[&str]) -> PathBuf {
    success(root, &["new", name]);
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../content/examples")
        .join(name);
    let project = root.join(name);
    for path in files {
        fs::copy(source.join(path), project.join(path)).unwrap();
    }
    success(root, &["build", name]);
    project
}

#[path = "distribution/creature.rs"]
mod creature;

#[path = "distribution/presentation.rs"]
mod presentation;

#[path = "distribution/rust_panic.rs"]
mod rust_panic;
