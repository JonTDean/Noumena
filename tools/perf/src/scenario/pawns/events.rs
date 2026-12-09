//! `events-200` v0.5 paired scale benchmark: 200 concurrent events vs. 0 events on a v0.4 colony.

use super::find_surface;
use crate::scenario::{PerfResult, Scenario, ScenarioError};
use noumena_mod_sdk::{
    Coord,
    schema::{DesignationKind, EventCause, EventCommand, EventKind, PawnCommand, StructureKind},
};
use noumena_server::{
    ServerConfig, build_fresh_server_app, embark_world, inject_event_command,
    inject_player_command, project_events,
};
use noumena_sim::{SimSpeed, TickPacing, run_tick};
use noumena_world::WorldConfig;
use std::time::{Duration, Instant};

fn run_colony(
    seed: u64,
    ticks: u64,
    spawn_events: usize,
) -> Result<(Duration, usize), ScenarioError> {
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
                x: site.x + 7,
                y: site.y + 7,
                z: site.z,
            },
        }
        .encode(),
    );
    let kinds = [
        EventKind::Drought,
        EventKind::Heatwave,
        EventKind::ColdSnap,
        EventKind::Rainstorm,
        EventKind::Blight,
    ];
    for i in 0..spawn_events {
        let _ = inject_event_command(
            app.world_mut(),
            EventCommand::TriggerEvent {
                kind: kinds[i % kinds.len()],
                cause: EventCause::Director,
                center: Coord {
                    x: 8 + ((i as i32 * 13) % 112),
                    y: 8 + ((i as i32 * 17) % 112),
                    z: site.z,
                },
                radius: 4,
                intensity: 2,
                duration: 4000,
                custom_tag: 0,
            }
            .encode(),
        );
    }
    for _ in 0..32 {
        if !run_tick(app.world_mut()) {
            return Err("simulation halted during events-200 warmup".into());
        }
    }
    let active = project_events(app.world()).map_or(0, |s| s.events.len());
    let started = Instant::now();
    for _ in 0..ticks {
        if !run_tick(app.world_mut()) {
            return Err("simulation halted during events-200 run".into());
        }
    }
    Ok((started.elapsed(), active))
}

pub(crate) fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    let (base_elapsed, _) = run_colony(seed, scenario.ticks, 0)?;
    let (ev_elapsed, active) = run_colony(seed, scenario.ticks, 200)?;
    if active < 200 {
        return Err(format!("expected >= 200 active events, got {active}").into());
    }
    let base_ms = base_elapsed.as_secs_f64() * 1000.0;
    let ev_ms = ev_elapsed.as_secs_f64() * 1000.0;
    let overhead_pct = ((ev_ms - base_ms) / base_ms.max(0.001)) * 100.0;
    if overhead_pct > 10.0 {
        return Err(format!(
            "events-200 overhead {overhead_pct:.2}% exceeds 10.0% budget (base={base_ms:.2}ms, events={ev_ms:.2}ms)"
        )
        .into());
    }
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, ev_elapsed);
    result.details.insert("active_events".into(), active as u64);
    result
        .details
        .insert("baseline_us".into(), base_elapsed.as_micros() as u64);
    result
        .details
        .insert("events_us".into(), ev_elapsed.as_micros() as u64);
    result.details.insert(
        "overhead_bps".into(),
        (overhead_pct.max(0.0) * 100.0).round() as u64,
    );
    Ok(result)
}
