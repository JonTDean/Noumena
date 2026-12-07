#![cfg(unix)]

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_noumena-server");

fn spawn(args: &[&str]) -> Child {
    Command::new(BIN)
        .args(args)
        .env_remove("NOUMENA_TICKS")
        .env_remove("NOUMENA_HEALTH_ADDR")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn sigterm(child: &Child) {
    let status = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status();
    assert!(status.unwrap().success());
}

/// Waits up to `limit` for the child to exit and returns its exit status.
fn wait_within(child: &mut Child, limit: Duration) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if start.elapsed() > limit {
            child.kill().ok();
            panic!("server did not exit within {limit:?}");
        }
        sleep(Duration::from_millis(20));
    }
}

#[test]
fn sigterm_stops_server_promptly() {
    let mut child = spawn(&[]);
    sleep(Duration::from_millis(300));
    sigterm(&child);
    let status = wait_within(&mut child, Duration::from_secs(5));
    assert!(status.success(), "{status:?}");
    let mut stdout = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    assert!(stdout.starts_with("tick="), "{stdout:?}");
}

#[test]
fn health_endpoint_reports_ticks() {
    let mut child = spawn(&["--health-addr", "127.0.0.1:0"]);
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut line = String::new();
    stderr.read_line(&mut line).unwrap();
    let addr = line
        .trim()
        .strip_prefix("health listening on ")
        .expect(&line)
        .to_owned();
    let check = Command::new(BIN)
        .args(["healthcheck", "--addr", &addr])
        .output()
        .unwrap();
    sigterm(&child);
    wait_within(&mut child, Duration::from_secs(5));
    assert!(check.status.success(), "{check:?}");
    assert!(String::from_utf8_lossy(&check.stdout).starts_with("ok tick="));
}

#[path = "scenarios/life/soak.rs"]
mod ecology_soak;
