//! `pawns-1k` v0.4 scale scenario: 1,000 working pawns alongside v0.2 ecology at >= 3x speed.

pub(crate) mod events;

use super::{PerfResult, Scenario, ScenarioError};
use bevy_math::IVec3;
use noumena_mod_sdk::{
    Coord,
    schema::{DesignationKind, PawnCommand, StructureKind, ZoneKind},
};
use noumena_server::{
    ServerConfig, build_fresh_server_app, embark_world, inject_player_command, project_colony,
};
use noumena_sim::{SimSpeed, TickPacing, run_tick};
use noumena_world::{ChunkStore, WorldConfig, WorldGen};
use std::time::Instant;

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
                skills: [6, 6, 5, 5, 4],
                name: format!("Col{i}"),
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
    if !run_tick(app.world_mut()) {
        return Err("failed to spawn 1,000 pawns".into());
    }
    let spawned = project_colony(app.world()).map_or(0, |s| s.pawns.len());
    if spawned != 1000 {
        return Err(format!("expected 1000 pawns, spawned {spawned}").into());
    }
    // Designate ongoing mining, building, and stockpile hauling work for the 1,000-pawn colony.
    let _ = inject_player_command(
        app.world_mut(),
        PawnCommand::Designate {
            kind: DesignationKind::Zone(ZoneKind::Stockpile),
            min: Coord {
                x: site.x - 10,
                y: site.y - 10,
                z: site.z,
            },
            max: Coord {
                x: site.x - 4,
                y: site.y - 4,
                z: site.z,
            },
        }
        .encode(),
    );
    let _ = inject_player_command(
        app.world_mut(),
        PawnCommand::Designate {
            kind: DesignationKind::Build(StructureKind::Floor),
            min: Coord {
                x: site.x + 2,
                y: site.y + 2,
                z: site.z,
            },
            max: Coord {
                x: site.x + 9,
                y: site.y + 9,
                z: site.z,
            },
        }
        .encode(),
    );
    let _ = inject_player_command(
        app.world_mut(),
        PawnCommand::Designate {
            kind: DesignationKind::Mine,
            min: Coord {
                x: site.x - 4,
                y: site.y + 2,
                z: site.z - 1,
            },
            max: Coord {
                x: site.x + 3,
                y: site.y + 9,
                z: site.z - 1,
            },
        }
        .encode(),
    );
    // Warmup 32 ticks, then measure `scenario.ticks` ticks.
    for _ in 0..32 {
        if !run_tick(app.world_mut()) {
            return Err("simulation halted during pawns-1k warmup".into());
        }
    }
    let started = Instant::now();
    for _ in 0..scenario.ticks {
        if !run_tick(app.world_mut()) {
            return Err("simulation halted during pawns-1k run".into());
        }
    }
    let elapsed = started.elapsed();
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result.details.insert("pawns".into(), spawned as u64);
    result.details.insert(
        "final_tick".into(),
        app.world().resource::<noumena_core::SimTick>().get(),
    );
    Ok(result)
}

pub(crate) fn find_surface(app: &mut bevy_app::App) -> IVec3 {
    app.world_mut()
        .resource_scope(|world, mut store: bevy_ecs::prelude::Mut<ChunkStore>| {
            let wg = world.resource::<WorldGen>();
            for dz in (1..wg.config.levels as i32 - 1).rev() {
                let p = IVec3::new(64, 64, dz);
                if store.tile(wg, p).is_walkable() && !store.tile(wg, p - IVec3::Z).is_walkable() {
                    return p;
                }
            }
            IVec3::new(64, 64, 16)
        })
}
