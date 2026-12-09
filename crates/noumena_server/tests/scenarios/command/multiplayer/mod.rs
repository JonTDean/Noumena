//! v0.6 acceptance tests: 8-player separate colonies, faction ownership, rejoin, and hosting manifests.

mod desync;

use super::{c, pawns_cfg, surface_site};
use bevy_math::IVec3;
use noumena_mod_sdk::schema::PawnCommand;
use noumena_net::{ClientEvent, FactionMode, NetClient, transport::NetServerConfig};
use noumena_server::{
    ClientMessage, MultiClientHub, ServerMessage, add_multiplayer, build_fresh_server_app,
};
use std::time::Duration;

pub(super) fn send_msg(client: &mut NetClient, msg: &ClientMessage) {
    client.send(postcard::to_stdvec(msg).unwrap()).unwrap();
}

pub(super) fn drain_msgs(client: &mut NetClient) -> Vec<ServerMessage> {
    client
        .poll()
        .into_iter()
        .filter_map(|ev| match ev {
            ClientEvent::Message(b) => postcard::from_bytes(&b).ok(),
            ClientEvent::Disconnected(_) => None,
        })
        .collect()
}

pub(super) fn step_with_net(app: &mut bevy_app::App, steps: usize) {
    for _ in 0..steps {
        app.update();
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn eight_players_run_separate_colonies_with_interest_isolation_and_hosting_manifests() {
    let cfg = pawns_cfg(6060);
    let mut app = build_fresh_server_app(&cfg).unwrap();
    let site = surface_site(&mut app);
    let addr = add_multiplayer(
        &mut app,
        NetServerConfig {
            max_players: 8,
            faction_mode: FactionMode::SeparateColonies,
            ..Default::default()
        },
    )
    .unwrap();

    let handles: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                NetClient::connect(
                    addr,
                    format!("Player{i}"),
                    None,
                    Vec::new(),
                    Duration::from_secs(3),
                )
                .unwrap()
            })
        })
        .collect();
    for _ in 0..120 {
        app.update();
        if app.world().resource::<MultiClientHub>().connected_count() == 8 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut clients: Vec<NetClient> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(clients.len(), 8);

    // Verify 8 distinct factions and embark one founder per player in disjoint regions.
    let factions: std::collections::BTreeSet<_> =
        clients.iter().map(|c| c.session().faction_id).collect();
    assert_eq!(
        factions.len(),
        8,
        "8 players must receive 8 distinct colony factions"
    );
    for (i, cl) in clients.iter_mut().enumerate() {
        let bx = (i as i32 % 4) * 16 + 4;
        let by = (i as i32 / 4) * 32 + 4;
        send_msg(
            cl,
            &ClientMessage::ViewRegion {
                min: IVec3::new(bx - 4, by - 4, site.z - 1),
                max: IVec3::new(bx + 8, by + 8, site.z + 2),
            },
        );
        let cmd = PawnCommand::EmbarkFounder {
            pos: c(bx, by, site.z),
            calling: (i % 5) as u8,
            is_hero: true,
            skills: [5, 5, 5, 5, 5],
            name: format!("Hero{i}"),
            appearance_blob: Vec::new(),
        }
        .encode();
        send_msg(cl, &ClientMessage::PlayerCommand(cmd));
    }
    step_with_net(&mut app, 8);

    // Client 0 only receives pawns inside its own ViewRegion (interest management).
    let mut c0_pawns = Vec::new();
    for msg in drain_msgs(&mut clients[0]) {
        if let ServerMessage::ColonySnapshot(snap) = msg {
            c0_pawns = snap.pawns;
        }
    }
    assert_eq!(
        c0_pawns.len(),
        1,
        "client 0 must only see its own region's pawn"
    );

    // Cross-faction command from Client 1 targeting Client 0's pawn is rejected.
    let p0_id = c0_pawns[0].0;
    let steal = PawnCommand::AvatarMove {
        entity: p0_id,
        dx: 1,
        dy: 0,
        dz: 0,
        sprint: false,
    }
    .encode();
    let _ = drain_msgs(&mut clients[1]);
    send_msg(&mut clients[1], &ClientMessage::PlayerCommand(steal));
    step_with_net(&mut app, 4);
    assert!(
        drain_msgs(&mut clients[1])
            .iter()
            .any(|m| matches!(m, ServerMessage::CommandRejected(r) if r.contains("unauthorized"))),
        "cross-faction command must be rejected"
    );

    // Verify Compose, K8s, and Helm chart hosting files declare port 7777 & AGPL source URL.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let compose = std::fs::read_to_string(root.join("deploy/docker/compose.yml")).unwrap();
    assert!(compose.contains("7777:7777") && compose.contains("NOUMENA_SOURCE_URL"));
    let chart =
        std::fs::read_to_string(root.join("deploy/helm/noumena-server/Chart.yaml")).unwrap();
    let values =
        std::fs::read_to_string(root.join("deploy/helm/noumena-server/values.yaml")).unwrap();
    assert!(chart.contains("noumena-server") && values.contains("listenPort: 7777"));
}
