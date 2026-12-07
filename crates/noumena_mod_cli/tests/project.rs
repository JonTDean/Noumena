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

#[test]
fn build_preserves_author_inputs_and_replaces_a_previous_component() {
    let temp = tempfile::tempdir().unwrap();
    let project = temp.path().join("author inputs");
    assert!(cli("new", &project).status.success());
    let manifest = project.join("package.toml");
    let original = fs::read_to_string(&manifest).unwrap();
    fs::write(project.join("author.wasm"), b"hand-authored input").unwrap();
    for name in [
        "package.toml",
        "creature.toml",
        "Cargo.toml",
        "src/lib.rs",
        "author.wasm",
    ] {
        fs::write(&manifest, original.replace("rule.wasm", name)).unwrap();
        let path = project.join(name);
        let previous = fs::read(&path).unwrap();
        let result = cli("build", &project);
        assert!(
            !result.status.success(),
            "build accepted author input {name}"
        );
        assert!(fs::read(&path).unwrap() == previous, "changed {name}");
    }

    fs::write(&manifest, &original).unwrap();
    assert!(cli("build", &project).status.success());
    let output = project.join("rule.wasm");
    let previous = fs::read(&output).unwrap();
    fs::write(project.join("portrait"), &previous).unwrap();
    fs::write(
        &manifest,
        original
            .replace("server =", "assets = ['portrait']\nserver =")
            .replace("rule.wasm", "portrait"),
    )
    .unwrap();
    assert!(
        !cli("build", &project).status.success(),
        "overlapping asset accepted"
    );
    assert_eq!(fs::read(project.join("portrait")).unwrap(), previous);
    fs::write(&manifest, &original).unwrap();
    let source = project.join("src/lib.rs");
    let changed = fs::read_to_string(&source).unwrap().replace(
        "host.context()?.tick.to_le_bytes()",
        "host.context()?.tick.wrapping_add(1).to_le_bytes()",
    );
    fs::write(source, changed).unwrap();
    assert!(cli("build", &project).status.success());
    assert!(
        fs::read(output).unwrap() != previous,
        "old component was retained"
    );

    let asset = "caf\u{e9}.wasm";
    let alias = "cafe\u{301}.wasm";
    fs::write(project.join(asset), &previous).unwrap();
    if !project.join(alias).try_exists().unwrap() {
        // Use the same file identity on filesystems that distinguish these spellings.
        fs::hard_link(project.join(asset), project.join(alias)).unwrap();
    }
    fs::write(
        &manifest,
        original
            .replace("server =", &format!("assets = ['{asset}']\nserver ="))
            .replace("rule.wasm", alias),
    )
    .unwrap();
    let rejected = cli("build", &project);
    assert!(!rejected.status.success(), "replaced the aliased asset");
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("conflicts with package input"));
    assert!(fs::read(project.join(asset)).unwrap() == previous);
    assert!(fs::read(project.join(alias)).unwrap() == previous);
}
