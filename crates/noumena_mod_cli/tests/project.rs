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

#[test]
fn builds_a_real_component_and_preserves_it_on_compiler_failure() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("guest with spaces");
    assert!(cli("new", &project).status.success());
    let result = cli("build", &project);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let bytes = fs::read(project.join("rule.wasm")).unwrap();
    assert_eq!(&bytes[..8], b"\0asm\x0d\0\x01\0");
    fs::write(
        project.join("src/lib.rs"),
        "compile_error!(\"broken guest\");",
    )
    .unwrap();
    let result = cli("build", &project);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("broken guest"));
    assert_eq!(fs::read(project.join("rule.wasm")).unwrap(), bytes);
    let result = Command::new(env!("CARGO_BIN_EXE_noumena-mod"))
        .env("CARGO", project.join("missing cargo"))
        .arg("build")
        .arg(&project)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("missing cargo"));
}

#[test]
fn client_bindings_export_from_the_external_forbid_unsafe_guest() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("presentation");
    assert!(cli("new", &project).status.success());
    let manifest = project.join("package.toml");
    let text = fs::read_to_string(&manifest)
        .unwrap()
        .replace("server =", "client = 'client.wasm'\nserver =");
    fs::write(manifest, text).unwrap();
    let client = project.join("client guest");
    assert!(cli("new", &client).status.success());
    let source = r#"#![forbid(unsafe_code)]
use noumena_mod_sdk::guest::bindings::client as bindings;
use bindings::noumena::api::types::{Instance, InputEvent};
struct Presentation;
impl bindings::Guest for Presentation {
    fn present(_: u64, _: Vec<Instance>, _: Vec<InputEvent>) -> u32 {
        let bytes = noumena_mod_sdk::schema::encode_draws(&[]).unwrap();
        bindings::noumena::api::client::publish_draws(&bytes)
    }
}
bindings::export_client!(Presentation with_types_in bindings);
"#;
    fs::write(client.join("src/lib.rs"), source).unwrap();
    let build = |args: &[&str]| {
        let result = Command::new(env!("CARGO_BIN_EXE_noumena-mod"))
            .arg("build")
            .arg(&project)
            .args(args)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    };
    build(&["--world", "server"]);
    build(&[
        "--world",
        "client",
        "--manifest-path",
        "client guest/Cargo.toml",
    ]);
    let result = cli("test", &project);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
