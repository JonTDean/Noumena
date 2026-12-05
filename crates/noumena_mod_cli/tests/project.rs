use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn cli(command: &str, dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_noumena-mod"))
        .args([command.as_ref(), dir.as_os_str()])
        .output()
        .unwrap()
}

#[test]
fn new_installs_guest_sources_and_refuses_existing_directories() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("my creature");
    let result = cli("new", &project);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let sdk = fs::read_to_string(project.join("vendor/crates/noumena_mod_sdk/Cargo.toml")).unwrap();
    assert!(!sdk.contains("workspace = true"));
    assert!(sdk.contains("MIT OR Apache-2.0"));
    assert!(project.join("vendor/wit/api/worlds.wit").is_file());
    let source = project.join("src/lib.rs");
    fs::write(&source, b"hand edits").unwrap();
    assert!(!cli("new", &project).status.success());
    assert_eq!(fs::read(source).unwrap(), b"hand edits");
}
