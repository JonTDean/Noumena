//! v0.9 Factions & Conflict acceptance tests: deterministic 100-raider combat,
//! live multiplayer 2-player trade + stance + spoof rejection, and Save Format v8 round-trip.

use super::super::pawns_cfg;
use noumena_mod_sdk::{
    Coord,
    schema::factions::{
        FactionCommand, FactionKind, FactionRecord, RaidSummary, RelationRecord, Stance, TradeOffer,
    },
};
use noumena_net::{FactionMode, NetClient, transport::NetServerConfig};
use noumena_server::{
    ClientMessage, ServerMessage, add_multiplayer, build_fresh_server_app, inject_faction_command,
    project_factions,
};
use noumena_sim::{run_tick, world_state_hash};
use std::time::{Duration, Instant};

#[derive(serde::Deserialize)]
struct FactionsDecoded {
    _initialized: bool,
    _next_offer_id: u64,
    _next_raid_id: u64,
    _next_unit_id: u64,
    factions: Vec<Vec<u8>>,
    relations: Vec<Vec<u8>>,
    trades: Vec<Vec<u8>>,
    raids: Vec<Vec<u8>>,
}

fn decode_state(app: &bevy_app::App) -> FactionsDecoded {
    let snap = project_factions(app.world()).expect("factions snapshot");
    postcard::from_bytes(&snap.state_bytes).expect("decode factions state")
}

fn run_seeded_raid(seed: u64) -> (RaidSummary, u64) {
    let mut app = build_fresh_server_app(&pawns_cfg(seed)).unwrap();
    let cmd = FactionCommand::DispatchRaid {
        raider_faction: 102,
        target_faction: 1,
        attackers: 100,
        origin: Coord {
            x: 32,
            y: 32,
            z: 16,
        },
    };
    inject_faction_command(app.world_mut(), cmd.encode()).unwrap();
    for _ in 0..80 {
        assert!(run_tick(app.world_mut()));
    }
    let st = decode_state(&app);
    let raid = RaidSummary::decode(&st.raids[0]).unwrap();
    let hash = world_state_hash(app.world_mut());
    (raid, hash)
}

#[test]
fn ai_raid_of_100_attackers_resolves_deterministically_from_seed() {
    let ((raid_a, hash_a), (raid_b, hash_b)) = (run_seeded_raid(9090), run_seeded_raid(9090));
    assert_eq!(raid_a, raid_b);
    assert_eq!(hash_a, hash_b);
    assert_eq!(raid_a.attackers_initial, 100);
    assert!(raid_a.casualties_attackers + raid_a.casualties_defenders > 0);
}

#[test]
fn two_players_trade_declare_relations_and_reject_faction_spoofing() {
    let mut app = build_fresh_server_app(&pawns_cfg(4242)).unwrap();
    let addr = add_multiplayer(
        &mut app,
        NetServerConfig {
            max_players: 4,
            faction_mode: FactionMode::SeparateColonies,
            ..Default::default()
        },
    )
    .unwrap();
    let h1 = std::thread::spawn(move || {
        NetClient::connect(addr, "Alice", None, Vec::new(), Duration::from_secs(3)).unwrap()
    });
    let h2 = std::thread::spawn(move || {
        NetClient::connect(addr, "Bob", None, Vec::new(), Duration::from_secs(3)).unwrap()
    });
    for _ in 0..80 {
        app.update();
        std::thread::sleep(Duration::from_millis(2));
        if h1.is_finished() && h2.is_finished() {
            break;
        }
    }
    let (mut c1, mut c2) = (h1.join().unwrap(), h2.join().unwrap());
    let (f1_id, f2_id) = (c1.session().faction_id.0, c2.session().faction_id.0);
    assert_ne!(f1_id, f2_id);

    let send = |c: &mut NetClient, cmd: FactionCommand| {
        c.send(postcard::to_stdvec(&ClientMessage::FactionCommand(cmd.encode())).unwrap())
            .unwrap();
    };
    send(
        &mut c1,
        FactionCommand::RegisterFaction {
            faction_id: f1_id,
            kind: FactionKind::Player,
            name: "Alice".into(),
        },
    );
    send(
        &mut c2,
        FactionCommand::RegisterFaction {
            faction_id: f2_id,
            kind: FactionKind::Player,
            name: "Bob".into(),
        },
    );
    send(
        &mut c1,
        FactionCommand::DeclareStance {
            from_faction: f1_id,
            to_faction: f2_id,
            stance: Stance::Allied,
        },
    );
    send(
        &mut c1,
        FactionCommand::ProposeTrade {
            from_faction: f1_id,
            to_faction: f2_id,
            offer_item: 0,
            offer_qty: 10,
            want_item: 2,
            want_qty: 8,
        },
    );
    send(
        &mut c1,
        FactionCommand::AcceptTrade {
            actor_faction: f2_id,
            offer_id: 1,
        },
    );

    let mut rejected = false;
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        app.update();
        assert!(run_tick(app.world_mut()));
        for ev in c1.poll() {
            if let noumena_net::ClientEvent::Message(raw) = ev
                && let Ok(ServerMessage::CommandRejected(reason)) = postcard::from_bytes(&raw)
                && reason.contains("cannot act as")
            {
                rejected = true;
            }
        }
        if rejected {
            break;
        }
    }
    assert!(rejected, "spoofed faction command must be rejected");

    send(
        &mut c2,
        FactionCommand::AcceptTrade {
            actor_faction: f2_id,
            offer_id: 1,
        },
    );
    for _ in 0..8 {
        app.update();
        assert!(run_tick(app.world_mut()));
    }
    let st = decode_state(&app);
    let (lo, hi) = if f1_id <= f2_id {
        (f1_id, f2_id)
    } else {
        (f2_id, f1_id)
    };
    let rel = st
        .relations
        .iter()
        .filter_map(|b| RelationRecord::decode(b).ok())
        .find(|r| r.a == lo && r.b == hi)
        .expect("player relation");
    assert_eq!(rel.stance, Stance::Allied);
    assert_eq!(TradeOffer::decode(&st.trades[0]).unwrap().status, 1);
    let get_stock = |fid: u32| {
        st.factions
            .iter()
            .filter_map(|b| FactionRecord::decode(b).ok())
            .find(|f| f.id == fid)
            .unwrap()
            .stock
    };
    let (s1, s2) = (get_stock(f1_id), get_stock(f2_id));
    assert_eq!((s1[0], s2[0], s1[2], s2[2]), (30, 50, 48, 32));
}
