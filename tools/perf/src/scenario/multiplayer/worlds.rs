//! `worlds-background` v0.7 scale benchmark: focused world at v0.5 scale + 4 active background
//! worlds, measuring 3x speed headroom (>= 180 TPS), background share <= 25%, and warm load <= 5 s.

use super::super::pawns::find_surface;
use super::super::{PerfResult, Scenario, ScenarioError};
use bevy_math::IVec3;
use noumena_mod_sdk::{
    Coord,
    schema::{
        EventCause, EventCommand, EventKind, PawnCommand,
        worlds::{TravelManifest, WorldCommand, encode_world_command},
    },
};
use noumena_server::{
    ServerConfig, build_fresh_server_app, inject_event_command, inject_player_command,
    inject_world_command, load_world, project_worlds, save_world,
};
use noumena_sim::{SimSpeed, TickPacing};
use noumena_world::WorldConfig;
use std::time::Instant;

fn make_colony_app(seed: u64) -> Result<(bevy_app::App, IVec3), ScenarioError> {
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
    for i in 0..1000 {
        let cmd = PawnCommand::EmbarkFounder {
            pos: Coord {
                x: site.x + (i % 32) - 16,
                y: site.y + (i / 32) - 16,
                z: site.z,
            },
            calling: (i % 5) as u8,
            is_hero: i == 0,
            skills: [6, 6, 5, 5, 4],
            name: format!("W{i}"),
            appearance_blob: Vec::new(),
        };
        inject_player_command(app.world_mut(), cmd.encode())?;
    }
    for i in 0..200 {
        let ev = EventCommand::TriggerEvent {
            kind: EventKind::from_tag((i % 7) as u8, 0).unwrap_or(EventKind::Drought),
            cause: EventCause::Director,
            center: Coord {
                x: 16 + (i % 96),
                y: 16 + ((i * 7) % 96),
                z: site.z,
            },
            radius: 10,
            intensity: 3,
            duration: 1200,
            custom_tag: 0,
        };
        inject_event_command(app.world_mut(), ev.encode())?;
    }
    app.update();
    Ok((app, site))
}

pub(in crate::scenario) fn run(
    scenario: &Scenario,
    seed: u64,
) -> Result<PerfResult, ScenarioError> {
    // 1. Baseline: focused world at v0.5 scale (1,000 pawns + 200 concurrent events, 0 bg worlds).
    let (mut baseline_app, _) = make_colony_app(seed)?;
    let base_start = Instant::now();
    for _ in 0..scenario.ticks {
        baseline_app.update();
    }
    let base_elapsed = base_start.elapsed();

    // 2. Full v0.7: focused v0.5 world + 4 living background worlds with colonies.
    let (mut app, site) = make_colony_app(seed)?;
    inject_world_command(
        app.world_mut(),
        encode_world_command(&WorldCommand::ResearchGate { progress: 100 }),
    )?;
    inject_world_command(
        app.world_mut(),
        encode_world_command(&WorldCommand::BuildGate {
            stone_spent: 100,
            ore_spent: 40,
        }),
    )?;
    let word_sets = [
        vec!["verdant".into(), "iron".into()],
        vec!["frost".into(), "spire".into()],
        vec!["ember".into(), "quartz".into()],
        vec!["mire".into(), "timber".into()],
    ];
    for words in word_sets {
        inject_world_command(
            app.world_mut(),
            encode_world_command(&WorldCommand::OpenWorld { words }),
        )?;
    }
    app.update();
    for wid in 1..=4u32 {
        inject_world_command(
            app.world_mut(),
            encode_world_command(&WorldCommand::Travel(TravelManifest {
                from_world: 0,
                to_world: wid,
                pawns: 20,
                food: 100,
                wood: 80,
                stone: 60,
                ore: 20,
            })),
        )?;
    }
    app.update();

    let started = Instant::now();
    for _ in 0..scenario.ticks {
        app.update();
    }
    let elapsed = started.elapsed();

    // 3. Measure warm multi-world save load time (budget <= 5000 ms).
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("worlds_bench.noumena");
    save_world(app.world_mut(), &path, site)?;
    let mut reload_app = build_fresh_server_app(&ServerConfig {
        seed: 1,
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
    })?;
    let load_start = Instant::now();
    load_world(reload_app.world_mut(), &path)?;
    let load_ms = load_start.elapsed().as_secs_f64() * 1000.0;

    let bg_share_pct = if elapsed > base_elapsed {
        ((elapsed.as_secs_f64() - base_elapsed.as_secs_f64()) / elapsed.as_secs_f64()) * 100.0
    } else {
        0.0
    };
    let worlds_count = project_worlds(app.world()).map_or(0, |s| s.worlds.len() as u64);

    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result
        .details
        .insert("baseline_ms".into(), base_elapsed.as_millis() as u64);
    result
        .details
        .insert("bg_share_bps".into(), (bg_share_pct * 100.0) as u64);
    result
        .details
        .insert("warm_load_ms".into(), load_ms.round() as u64);
    result.details.insert("worlds_total".into(), worlds_count);

    if bg_share_pct > 25.0 {
        return Err(format!("background share {bg_share_pct:.2}% exceeds 25% budget").into());
    }
    if load_ms > 5000.0 {
        return Err(format!("warm multi-world load {load_ms:.1} ms exceeds 5000 ms budget").into());
    }
    Ok(result)
}
