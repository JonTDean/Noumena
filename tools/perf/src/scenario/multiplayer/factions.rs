//! `raid-100` v0.9 performance benchmark: 100 active raiders engaging a 1,000-pawn colony (>= 60 TPS).

use super::super::pawns::find_surface;
use super::super::{PerfResult, Scenario, ScenarioError};
use noumena_mod_sdk::{
    Coord,
    schema::{PawnCommand, factions::FactionCommand},
};
use noumena_server::{
    ServerConfig, build_fresh_server_app, embark_world, inject_faction_command, project_factions,
};
use noumena_sim::{SimSpeed, TickPacing, run_tick};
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
    let founders: Vec<Vec<u8>> = (0..1000)
        .map(|i| {
            PawnCommand::EmbarkFounder {
                pos: Coord {
                    x: site.x + (i % 32) - 16,
                    y: site.y + (i / 32) - 16,
                    z: site.z,
                },
                calling: (i % 5) as u8,
                is_hero: i == 0,
                skills: [5, 5, 5, 5, 5],
                name: format!("D{i}"),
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
    inject_faction_command(
        app.world_mut(),
        FactionCommand::DispatchRaid {
            raider_faction: 102,
            target_faction: 1,
            attackers: 100,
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
            return Err("simulation stopped during raid-100".into());
        }
    }
    let elapsed = started.elapsed();
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result.details.insert("colony_pawns".into(), 1000);
    result.details.insert("raid_attackers".into(), 100);
    result.details.insert(
        "factions_active".into(),
        u64::from(project_factions(app.world()).is_some()),
    );
    Ok(result)
}
