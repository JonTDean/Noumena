//! Unit & loopback TCP tests for `noumena_net` protocol version, AGPL §13, rejoin, and mods.

use noumena_net::{
    ClientEvent, DEFAULT_SOURCE_URL, FactionId, FactionMode, ModBundle, NetClient, NetServer,
    PROTOCOL_VERSION, ServerEvent, transport::NetServerConfig, unpack_mod_bundle,
};
use std::time::Duration;

fn pump_until<T>(mut step: impl FnMut() -> Option<T>) -> T {
    for _ in 0..200 {
        if let Some(v) = step() {
            return v;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("timed out waiting for loopback TCP event");
}

#[test]
fn protocol_version_mismatch_refused_with_clear_message() {
    let mut server = NetServer::bind(NetServerConfig {
        protocol_version: PROTOCOL_VERSION + 1,
        ..Default::default()
    })
    .unwrap();
    let addr = server.local_addr();
    let handle = std::thread::spawn(move || {
        NetClient::connect(addr, "Alice", None, Vec::new(), Duration::from_secs(2))
    });
    for _ in 0..80 {
        let _ = server.poll();
        std::thread::sleep(Duration::from_millis(2));
        if handle.is_finished() {
            break;
        }
    }
    let err = handle.join().unwrap().expect_err("must reject mismatch");
    let server_tag = format!("v{}", PROTOCOL_VERSION + 1);
    let client_tag = format!("v{PROTOCOL_VERSION}");
    assert!(
        err.contains(&server_tag) && err.contains(&client_tag),
        "clear version error required, got: {err}"
    );
}

#[test]
fn handshake_advertises_agpl_source_url_distributes_mods_and_supports_rejoin() {
    let bundle = ModBundle::from_files(
        "sample.net_mod".into(),
        vec![("package.toml".into(), b"id = 'sample.net_mod'\n".to_vec())],
    );
    let mut server = NetServer::bind(NetServerConfig {
        source_url: "https://example.org/custom-noumena-fork".into(),
        mod_bundles: vec![bundle.clone()],
        ..Default::default()
    })
    .unwrap();
    let addr = server.local_addr();

    let h = std::thread::spawn(move || {
        NetClient::connect(addr, "Alden", None, Vec::new(), Duration::from_secs(2)).unwrap()
    });
    let joined = pump_until(|| {
        server.poll().into_iter().find_map(|e| match e {
            ServerEvent::Joined { session, resumed } => Some((session, resumed)),
            _ => None,
        })
    });
    let mut client = h.join().unwrap();
    assert!(!joined.1);
    assert_eq!(
        client.session().source_url,
        "https://example.org/custom-noumena-fork"
    );
    assert_eq!(client.received_mods().len(), 1);
    let cache = tempfile::tempdir().unwrap();
    let unpacked = unpack_mod_bundle(cache.path(), &client.received_mods()[0]).unwrap();
    assert!(unpacked.join("package.toml").exists());

    // Round-trip payload, disconnect, then rejoin with resume_token.
    client.send(b"hello-world".to_vec()).unwrap();
    let got = pump_until(|| {
        server.poll().into_iter().find_map(|e| match e {
            ServerEvent::Message { payload, .. } => Some(payload),
            _ => None,
        })
    });
    assert_eq!(got, b"hello-world");
    let token = client.session().resume_token;
    let orig_pid = client.session().player_id;
    let orig_fid = client.session().faction_id;
    drop(client);
    let _ = pump_until(|| {
        server.poll().into_iter().find_map(|e| match e {
            ServerEvent::Disconnected { player } => Some(player),
            _ => None,
        })
    });

    let h2 = std::thread::spawn(move || {
        NetClient::connect(
            addr,
            "Alden",
            Some(token),
            vec![bundle.content_hash],
            Duration::from_secs(2),
        )
        .unwrap()
    });
    let rejoined = pump_until(|| {
        server.poll().into_iter().find_map(|e| match e {
            ServerEvent::Joined { session, resumed } => Some((session, resumed)),
            _ => None,
        })
    });
    let mut client2 = h2.join().unwrap();
    assert!(rejoined.1, "must report resumed = true");
    assert_eq!(client2.session().player_id, orig_pid);
    assert_eq!(client2.session().faction_id, orig_fid);
    assert!(
        client2.received_mods().is_empty(),
        "cached mod must not be re-downloaded"
    );
    server.send_to(orig_pid, b"welcome-back".to_vec()).unwrap();
    let msg = pump_until(|| {
        client2.poll().into_iter().find_map(|e| match e {
            ClientEvent::Message(b) => Some(b),
            _ => None,
        })
    });
    assert_eq!(msg, b"welcome-back");
}

#[test]
fn coop_mode_assigns_shared_faction_and_rejects_path_traversal_mods() {
    let mut server = NetServer::bind(NetServerConfig {
        faction_mode: FactionMode::CoopShared,
        ..Default::default()
    })
    .unwrap();
    let addr = server.local_addr();
    let t1 = std::thread::spawn(move || {
        NetClient::connect(addr, "P1", None, Vec::new(), Duration::from_secs(2)).unwrap()
    });
    let t2 = std::thread::spawn(move || {
        NetClient::connect(addr, "P2", None, Vec::new(), Duration::from_secs(2)).unwrap()
    });
    let mut joined = 0;
    for _ in 0..200 {
        for ev in server.poll() {
            if matches!(ev, ServerEvent::Joined { .. }) {
                joined += 1;
            }
        }
        if joined == 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let c1 = t1.join().unwrap();
    let c2 = t2.join().unwrap();
    assert_eq!(c1.session().faction_id, FactionId(1));
    assert_eq!(c2.session().faction_id, FactionId(1));
    assert_eq!(c1.session().source_url, DEFAULT_SOURCE_URL);

    let evil = ModBundle::from_files("evil.mod".into(), vec![("../escape.txt".into(), vec![1])]);
    let dir = tempfile::tempdir().unwrap();
    assert!(unpack_mod_bundle(dir.path(), &evil).is_err());
}
