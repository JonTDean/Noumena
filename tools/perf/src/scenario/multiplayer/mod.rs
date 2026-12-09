//! `multiplayer-8` v0.6 scale & bandwidth benchmark: 8 TCP clients + v0.5 events.

pub(super) mod factions;
pub(super) mod minspec;
pub(super) mod settlement;
pub(super) mod worlds;

use super::pawns::find_surface;
use super::{PerfResult, Scenario, ScenarioError};
use bevy_math::IVec3;
use noumena_mod_sdk::{
    Coord,
    schema::{EventCause, EventCommand, EventKind, PawnCommand},
};
use noumena_net::{FactionMode, NetClient, PlayerId, transport::NetServerConfig};
use noumena_server::{
    ClientMessage, MultiClientHub, ServerConfig, add_multiplayer, build_fresh_server_app,
    inject_event_command,
};
use noumena_sim::{SimSpeed, TickPacing};
use noumena_world::WorldConfig;
use std::time::{Duration, Instant};

pub(super) fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        speed: SimSpeed::X1,
        world: WorldConfig {
            width: 128,
            depth: 128,
            levels: 32,
            surface_level: 16,
            sea_level: 8,
        },
        ..Default::default()
    };
    let mut app = build_fresh_server_app(&config)?;
    let site = find_surface(&mut app);
    let addr = add_multiplayer(
        &mut app,
        NetServerConfig {
            max_players: 8,
            faction_mode: FactionMode::SeparateColonies,
            ..Default::default()
        },
    )?;

    let handles: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                NetClient::connect(
                    addr,
                    format!("Bot{i}"),
                    None,
                    Vec::new(),
                    Duration::from_secs(3),
                )
            })
        })
        .collect();
    for _ in 0..200 {
        app.update();
        if app.world().resource::<MultiClientHub>().connected_count() == 8 {
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut clients: Vec<NetClient> = handles
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect::<Result<_, _>>()
        .map_err(|e| format!("connect clients: {e}"))?;

    for (i, cl) in clients.iter_mut().enumerate() {
        let bx = 16 + (i as i32 % 4) * 28;
        let by = 24 + (i as i32 / 4) * 48;
        let view = postcard::to_stdvec(&ClientMessage::ViewRegion {
            min: IVec3::new(bx - 12, by - 12, site.z - 1),
            max: IVec3::new(bx + 12, by + 12, site.z + 2),
        })?;
        cl.send(view)?;
        for j in 0..8 {
            let cmd = PawnCommand::EmbarkFounder {
                pos: Coord {
                    x: bx + (j % 4),
                    y: by + (j / 4),
                    z: site.z,
                },
                calling: (j % 5) as u8,
                is_hero: j == 0,
                skills: [6, 6, 5, 5, 4],
                name: format!("P{i}_{j}"),
                appearance_blob: Vec::new(),
            }
            .encode();
            cl.send(postcard::to_stdvec(&ClientMessage::PlayerCommand(cmd))?)?;
        }
    }
    for i in 0..64 {
        let _ = inject_event_command(
            app.world_mut(),
            EventCommand::TriggerEvent {
                kind: if i % 2 == 0 {
                    EventKind::Drought
                } else {
                    EventKind::Rainstorm
                },
                cause: EventCause::Director,
                center: Coord {
                    x: 12 + (i * 11) % 104,
                    y: 12 + (i * 13) % 104,
                    z: site.z,
                },
                radius: 6,
                intensity: 2,
                duration: 4000,
                custom_tag: 0,
            }
            .encode(),
        );
    }

    // Warmup 32 ticks to finish initial slice baseline transfer before measuring steady-state bandwidth.
    for _ in 0..32 {
        app.update();
        for cl in &mut clients {
            let _ = cl.poll();
        }
    }
    let tx_before: u64 = (1..=8u32)
        .filter_map(|id| {
            app.world()
                .resource::<MultiClientHub>()
                .player_stats(PlayerId(id))
        })
        .map(|s| s.bytes_tx)
        .sum();

    let started = Instant::now();
    for _ in 0..scenario.ticks {
        app.update();
        for cl in &mut clients {
            let _ = cl.poll();
        }
    }
    let elapsed = started.elapsed();
    let tx_after: u64 = (1..=8u32)
        .filter_map(|id| {
            app.world()
                .resource::<MultiClientHub>()
                .player_stats(PlayerId(id))
        })
        .map(|s| s.bytes_tx)
        .sum();
    let steady_bytes = tx_after.saturating_sub(tx_before);
    // Steady-state average bandwidth per client at 60 TPS real-time speed (kbit/s).
    let bytes_per_client_per_tick = steady_bytes as f64 / (8.0 * scenario.ticks as f64);
    let kbps_per_client = (bytes_per_client_per_tick * 60.0 * 8.0) / 1000.0;
    if kbps_per_client > 256.0 {
        return Err(format!(
            "multiplayer-8 steady-state bandwidth {kbps_per_client:.2} kbit/s exceeds 256 kbit/s budget"
        )
        .into());
    }
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result.details.insert("clients".into(), 8);
    result
        .details
        .insert("steady_tx_bytes".into(), steady_bytes);
    result.details.insert(
        "kbps_per_client_x100".into(),
        (kbps_per_client * 100.0).round() as u64,
    );
    Ok(result)
}
