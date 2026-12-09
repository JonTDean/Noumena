//! v0.6 rejoin resynchronization, server-vs-client visible state hash (desync), and protocol mismatch.

use super::{drain_msgs, send_msg, step_with_net};
use crate::mod_cli::{c, pawns_cfg, surface_site};
use bevy_math::IVec3;
use noumena_mod_sdk::schema::PawnCommand;
use noumena_net::{
    NetClient, PROTOCOL_VERSION, ViewBounds, transport::NetServerConfig, visible_state_hash,
};
use noumena_server::{
    ClientMessage, MultiClientHub, ServerMessage, add_multiplayer, build_fresh_server_app,
};
use std::{collections::BTreeMap, time::Duration};

#[test]
fn disconnect_rejoin_resynchronizes_and_visible_hashes_agree() {
    let cfg = pawns_cfg(6061);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    let addr = add_multiplayer(&mut app, NetServerConfig::default()).unwrap();

    let h = std::thread::spawn(move || {
        NetClient::connect(addr, "Maren", None, Vec::new(), Duration::from_secs(3)).unwrap()
    });
    step_with_net(&mut app, 15);
    let mut client = h.join().unwrap();
    let token = client.session().resume_token;
    let min = IVec3::new(site.x - 8, site.y - 8, site.z);
    let max = IVec3::new(site.x + 8, site.y + 8, site.z + 1);
    let bounds = ViewBounds::new(min.to_array(), max.to_array());

    send_msg(&mut client, &ClientMessage::ViewRegion { min, max });
    send_msg(
        &mut client,
        &ClientMessage::PlayerCommand(
            PawnCommand::EmbarkFounder {
                pos: c(site.x, site.y, site.z),
                calling: 1,
                is_hero: true,
                skills: [6, 6, 5, 5, 4],
                name: "Maren".into(),
                appearance_blob: Vec::new(),
            }
            .encode(),
        ),
    );
    step_with_net(&mut app, 14);
    let _ = drain_msgs(&mut client);

    // Disconnect and rejoin with resume_token.
    drop(client);
    step_with_net(&mut app, 4);
    assert_eq!(
        app.world().resource::<MultiClientHub>().connected_count(),
        0
    );

    let h2 = std::thread::spawn(move || {
        NetClient::connect(
            addr,
            "Maren",
            Some(token),
            Vec::new(),
            Duration::from_secs(3),
        )
        .unwrap()
    });
    step_with_net(&mut app, 15);
    let mut rejoined = h2.join().unwrap();
    send_msg(&mut rejoined, &ClientMessage::ViewRegion { min, max });
    step_with_net(&mut app, 26);

    let mut slices: BTreeMap<[i32; 3], Vec<u32>> = BTreeMap::new();
    let mut pawns: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut events: Vec<(u64, Vec<u8>)> = Vec::new();
    let mut server_hash: Option<u64> = None;
    for msg in drain_msgs(&mut rejoined) {
        match msg {
            ServerMessage::ChunkSlice {
                coord,
                level,
                tiles,
            } => {
                slices.insert([coord.0.x, coord.0.y, level], tiles);
            }
            ServerMessage::SliceDelta {
                coord,
                level,
                changes,
            } => {
                if let Some(t) = slices.get_mut(&[coord.0.x, coord.0.y, level]) {
                    for (idx, val) in changes {
                        t[usize::from(idx)] = val;
                    }
                }
            }
            ServerMessage::ColonySnapshot(col) => pawns = col.pawns,
            ServerMessage::EventsSnapshot(ev) => events = ev.events,
            ServerMessage::VisibleHash { hash, .. } => server_hash = Some(hash),
            _ => {}
        }
    }
    assert_eq!(
        pawns.len(),
        1,
        "rejoined client must resynchronize colony pawn"
    );
    let srv_hash = server_hash.expect("server must emit VisibleHash");
    let slice_refs: Vec<([i32; 3], &[u32])> =
        slices.iter().map(|(k, v)| (*k, v.as_slice())).collect();
    let pawn_refs: Vec<(u64, &[u8])> = pawns.iter().map(|(i, b)| (*i, b.as_slice())).collect();
    let event_refs: Vec<(u64, &[u8])> = events.iter().map(|(i, b)| (*i, b.as_slice())).collect();
    let client_hash = visible_state_hash(bounds, &slice_refs, &pawn_refs, &event_refs);
    assert_eq!(
        client_hash, srv_hash,
        "client and server visible state hashes must agree bit-for-bit"
    );
}

#[test]
fn mismatched_protocol_server_refused_with_clear_message() {
    let cfg = pawns_cfg(6062);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let addr = add_multiplayer(
        &mut app,
        NetServerConfig {
            protocol_version: PROTOCOL_VERSION + 9,
            ..Default::default()
        },
    )
    .unwrap();
    let handle = std::thread::spawn(move || {
        NetClient::connect(addr, "Test", None, Vec::new(), Duration::from_secs(2))
    });
    for _ in 0..80 {
        app.update();
        if handle.is_finished() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let err = handle
        .join()
        .unwrap()
        .expect_err("must refuse incompatible server");
    let server_tag = format!("v{}", PROTOCOL_VERSION + 9);
    let client_tag = format!("v{PROTOCOL_VERSION}");
    assert!(
        err.contains(&server_tag) && err.contains(&client_tag),
        "expected clear protocol mismatch message, got: {err}"
    );
}
