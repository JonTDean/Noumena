use assert_cmd::Command;
use predicates::prelude::*;

fn server() -> Command {
    let mut cmd = Command::cargo_bin("noumena-server").unwrap();
    cmd.env_remove("NOUMENA_SEED")
        .env_remove("NOUMENA_TICKS")
        .env_remove("NOUMENA_TPS")
        .env_remove("NOUMENA_HEALTH_ADDR");
    cmd
}

/// Runs the server and returns its stdout, which must be exactly one status line.
fn stdout_of(args: &[&str]) -> String {
    let out = server().args(args).output().unwrap();
    assert!(out.status.success(), "{args:?} failed: {out:?}");
    let line = String::from_utf8(out.stdout).unwrap();
    let format = predicate::str::is_match(r"^tick=[0-9]+ hash=[0-9a-f]{16}\n$").unwrap();
    assert!(format.eval(&line), "not a status line: {line:?}");
    line
}

const STATUS_LINE: &str = r"^tick=600 hash=[0-9a-f]{16}\n$";

#[test]
fn ticks_run_prints_status_line() {
    let line = stdout_of(&["--seed", "42", "--ticks", "600", "--unlimited"]);
    assert!(
        predicate::str::is_match(STATUS_LINE).unwrap().eval(&line),
        "{line:?}"
    );
}

#[test]
fn same_seed_same_status_line() {
    let args = ["--seed", "42", "--ticks", "600", "--unlimited"];
    assert_eq!(stdout_of(&args), stdout_of(&args));
}

#[test]
fn different_seed_different_status_line() {
    let a = stdout_of(&["--seed", "42", "--ticks", "600", "--unlimited"]);
    let b = stdout_of(&["--seed", "43", "--ticks", "600", "--unlimited"]);
    assert_ne!(a, b);
}

#[test]
fn env_vars_configure_run() {
    let flags = stdout_of(&["--seed", "42", "--ticks", "600", "--unlimited"]);
    let out = server()
        .env("NOUMENA_SEED", "42")
        .env("NOUMENA_TICKS", "600")
        .arg("--unlimited")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), flags);
    assert!(flags.starts_with("tick=600 "), "{flags:?}");
}

#[test]
fn zero_ticks_prints_tick_zero() {
    let line = stdout_of(&["--ticks", "0", "--unlimited"]);
    assert!(line.starts_with("tick=0 hash="), "{line:?}");
}

#[test]
fn tps_zero_is_rejected() {
    server()
        .args(["--tps", "0", "--ticks", "1"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("tps"));
}

#[test]
fn invalid_levels_rejected() {
    server()
        .args(["--levels", "20", "--ticks", "1"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("levels"));
}

#[test]
fn levels_configure_world() {
    let line = stdout_of(&["--levels", "32", "--ticks", "1", "--unlimited"]);
    assert_ne!(line, stdout_of(&["--ticks", "1", "--unlimited"]));
}

#[test]
fn speed_flag_accepts_paused_to_3x() {
    for speed in ["1", "2", "3"] {
        let line = stdout_of(&["--speed", speed, "--ticks", "5", "--unlimited"]);
        assert!(line.starts_with("tick=5 "), "{speed}: {line:?}");
    }
    server()
        .args(["--speed", "4", "--ticks", "1"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("speed"));
}

#[test]
fn max_u64_seed_accepted() {
    let line = stdout_of(&[
        "--seed",
        "18446744073709551615",
        "--ticks",
        "1",
        "--unlimited",
    ]);
    assert!(line.starts_with("tick=1 "), "{line:?}");
}

#[test]
fn healthcheck_fails_when_nothing_listens() {
    server()
        .args(["healthcheck", "--addr", "127.0.0.1:1"])
        .assert()
        .code(1);
}

#[test]
fn cli_saves_and_resumes_at_the_saved_tick() {
    let dir = tempfile::tempdir().unwrap();
    let save = dir.path().join("world.noumena");
    let save = save.to_str().unwrap();
    stdout_of(&[
        "--seed",
        "42",
        "--ticks",
        "7",
        "--unlimited",
        "--save-on-exit",
        save,
    ]);
    let ecology = noumena_save::SaveReader::open(std::path::Path::new(save))
        .unwrap()
        .take_session()
        .unwrap()
        .0;
    assert!(ecology.animals_seeded);
    assert!(!ecology.plants.is_empty() && !ecology.animals.is_empty());
    let resumed = stdout_of(&["--ticks", "9", "--unlimited", "--load", save]);
    assert_eq!(
        resumed,
        stdout_of(&["--seed", "42", "--ticks", "9", "--unlimited"])
    );
}

#[cfg(feature = "dev")]
#[test]
fn cli_breach_changes_tick_zero() {
    let args = ["--seed", "42", "--ticks", "0", "--unlimited"];
    let before = stdout_of(&args);
    let after = stdout_of(&[&args[..], &["--breach", "160,160,20"]].concat());
    assert_ne!(before, after);
}

#[cfg(not(feature = "dev"))]
#[test]
fn production_cli_rejects_breach() {
    server()
        .args(["--ticks", "0", "--breach", "160,160,20"])
        .assert()
        .code(2);
}

#[test]
fn zero_tick_fresh_save_uses_the_embedded_camera() {
    use noumena_server::{ServerMessage, add_protocol, build_fresh_server_app};
    use std::sync::mpsc::channel;
    let mut app = build_fresh_server_app(&Default::default()).unwrap();
    let (_, commands) = channel();
    let (tx, messages) = channel();
    add_protocol(&mut app, commands, tx);
    let Some(ServerMessage::WorldReset {
        view: Some(focus), ..
    }) = messages.try_iter().next()
    else {
        panic!("fresh habitat must announce its focus")
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("zero");
    stdout_of(&[
        "--ticks",
        "0",
        "--unlimited",
        "--save-on-exit",
        path.to_str().unwrap(),
    ]);
    assert_eq!(
        noumena_save::SaveReader::open(&path).unwrap().header().view,
        focus.to_array()
    );
}

#[path = "scenarios/command/mod.rs"]
mod mod_cli;
