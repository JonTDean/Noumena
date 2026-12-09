//! `v1-minspec` v0.10 combined full-game benchmark: colonists + events + background worlds + raid + Save v8.

use super::super::pawns::find_surface;
use super::super::{PerfResult, Scenario, ScenarioError};
use noumena_mod_sdk::{
    Coord,
    schema::{
        EventCause, EventCommand, EventKind, PawnCommand,
        factions::FactionCommand,
        worlds::{WorldCommand, encode_world_command},
    },
};
use noumena_server::{
    ServerConfig, build_fresh_server_app, embark_world, inject_event_command,
    inject_faction_command, inject_world_command, load_world, save_world,
};
use noumena_sim::{SimSpeed, TickPacing, run_tick, world_state_hash};
use noumena_world::WorldConfig;
use std::time::Instant;

pub(in crate::scenario) fn run(
    scenario: &Scenario,
    seed: u64,
) -> Result<PerfResult, ScenarioError> {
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
    let founders: Vec<Vec<u8>> = (0..500)
        .map(|i| {
            PawnCommand::EmbarkFounder {
                pos: Coord {
                    x: site.x + (i % 25) - 12,
                    y: site.y + (i / 25) - 10,
                    z: site.z,
                },
                calling: (i % 5) as u8,
                is_hero: i == 0,
                skills: [5, 5, 5, 5, 5],
                name: format!("C{i}"),
                appearance_blob: Vec::new(),
            }
            .encode()
        })
        .collect();
    embark_world(
        app.world_mut(),
        seed,
        config.world.clone(),
        site,
        false,
        founders,
    )?;
    assert!(run_tick(app.world_mut()));

    for i in 0..50 {
        inject_event_command(
            app.world_mut(),
            EventCommand::TriggerEvent {
                kind: if i % 2 == 0 {
                    EventKind::Drought
                } else {
                    EventKind::Rainstorm
                },
                cause: EventCause::Director,
                center: Coord {
                    x: site.x + (i % 8),
                    y: site.y + (i / 8),
                    z: site.z,
                },
                radius: 6,
                intensity: 2,
                duration: 4000,
                custom_tag: 0,
            }
            .encode(),
        )?;
    }
    inject_world_command(
        app.world_mut(),
        encode_world_command(&WorldCommand::ResearchGate { progress: 120 }),
    )?;
    inject_world_command(
        app.world_mut(),
        encode_world_command(&WorldCommand::BuildGate {
            stone_spent: 120,
            ore_spent: 50,
        }),
    )?;
    for words in [
        vec!["ember".into(), "iron".into()],
        vec!["frost".into(), "spire".into()],
    ] {
        inject_world_command(
            app.world_mut(),
            encode_world_command(&WorldCommand::OpenWorld { words }),
        )?;
    }
    inject_faction_command(
        app.world_mut(),
        FactionCommand::DispatchRaid {
            raider_faction: 102,
            target_faction: 1,
            attackers: 40,
            origin: Coord {
                x: site.x,
                y: site.y,
                z: site.z,
            },
        }
        .encode(),
    )?;

    let started = Instant::now();
    for _ in 0..scenario.ticks {
        if !run_tick(app.world_mut()) {
            return Err("simulation halted during v1-minspec".into());
        }
    }
    let elapsed = started.elapsed();

    let dir = tempfile::tempdir()?;
    let path = dir.path().join("minspec.noumena");
    let hash_before = world_state_hash(app.world_mut());
    save_world(app.world_mut(), &path, site)?;
    let load_started = Instant::now();
    let mut loaded = build_fresh_server_app(&config)?;
    load_world(loaded.world_mut(), &path)?;
    let warm_load_ms = load_started.elapsed().as_millis() as u64;
    if world_state_hash(loaded.world_mut()) != hash_before {
        return Err("v1-minspec save/load hash mismatch".into());
    }

    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result.details.insert("pawns".into(), 500);
    result.details.insert("events".into(), 50);
    result.details.insert("bg_worlds".into(), 2);
    result.details.insert("raiders".into(), 40);
    result.details.insert("warm_load_ms".into(), warm_load_ms);
    Ok(result)
}
