mod counts;
mod fixture;
mod limits;
mod routes;
pub(super) use routes::run as routes;

use super::{PerfResult, Scenario, ScenarioError};
use noumena_core::SimTick;
use noumena_server::{ServerConfig, ServerMessage};
use noumena_sim::{
    TickPacing,
    ecology::{EcologyConfig, EcologyState, RequestedView},
};
use noumena_world::{ChunkCoord, ChunkStore};
use std::time::Instant;

pub(super) fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    let soak = scenario.name == "ecology-soak";
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        ..Default::default()
    };
    let mut app = fixture::seeded(&config, scenario.name)?;
    let cfg = app.world().resource::<EcologyConfig>().clone();
    let state = app.world().resource::<EcologyState>();
    let mut counts = counts::Counts::new(state);
    if state.population_counts() != (cfg.initial_plants as usize, cfg.initial_animals as usize) {
        return Err(format!(
            "founder shortfall: {:?} placed, {} plants/{} animals requested",
            state.population_counts(),
            cfg.initial_plants,
            cfg.initial_animals
        )
        .into());
    }
    let (messages, focus) = if soak {
        (None, None)
    } else {
        let (rx, focus) = fixture::subscribe(&mut app)?;
        (Some(rx), Some(focus))
    };
    app.finish();
    app.cleanup();
    let warmup = if soak { 0 } else { 64 };
    let mut started = Instant::now();
    let mut messages_drained = 0;
    let mut measured_start = state_counts(&app);
    // The limits scenario is the combined one, measured against the mod limits. Its measuring is
    // timed with it, so its rate is its own, not the combined one's.
    let mut limits = (scenario.name == "ecology-limits").then(limits::Limits::default);
    for t in 1..=warmup + scenario.ticks {
        if t == warmup + 1 {
            started = Instant::now();
            measured_start = state_counts(&app);
        }
        if let Some(limits) = &mut limits {
            limits.before(app.world_mut(), t)?;
        }
        app.update();
        if let Some(rx) = &messages {
            for m in rx.try_iter() {
                if let ServerMessage::CommandRejected(e) = m {
                    return Err(e.into());
                }
                messages_drained += u64::from(t > warmup);
            }
        }
        if app.world().resource::<SimTick>().get() != t {
            return Err(format!(
                "failed to advance tick {t}: {:?}",
                noumena_sim::simulation_error(app.world())
            )
            .into());
        }
        if let Some(limits) = &mut limits {
            limits.after(app.world())?;
        }
        let state = app.world().resource::<EcologyState>();
        counts.observe(state)?;
        if soak {
            counts::check_bounds(state, &cfg)?;
        }
    }
    let elapsed = started.elapsed();
    let state = app.world().resource::<EcologyState>();
    let view = app.world().resource::<RequestedView>();
    let active = |p| view.active(ChunkCoord::of(p));
    let mut r = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    counts.report(&mut r, soak)?;
    let active_animals = state
        .animals()
        .values()
        .filter(|a| active(a.position))
        .count();
    let active_plants = state
        .plants()
        .values()
        .filter(|p| active(p.position))
        .count();
    let combined = matches!(scenario.name, "ecology-combined" | "ecology-limits");
    if combined && (active_animals == 0 || active_plants == 0) {
        return Err("empty camera in combined workload".into());
    }
    let habitat = state.habitat().ok_or("missing habitat")?;
    for (key, value) in [
        ("samples", scenario.ticks),
        ("warmup_ticks", warmup),
        ("measured_start_plants", measured_start.0 as u64),
        ("measured_start_animals", measured_start.1 as u64),
        ("seed", seed),
        ("active_animals", active_animals as u64),
        (
            "ambient_animals",
            (state.animals().len() - active_animals) as u64,
        ),
        ("active_plants", active_plants as u64),
        (
            "ambient_plants",
            (state.plants().len() - active_plants) as u64,
        ),
        ("messages_drained", messages_drained),
        ("habitat_side", cfg.habitat_side.into()),
        ("habitat_min_x", habitat.min.x as u64),
        ("habitat_min_y", habitat.min.y as u64),
        ("plants_per_chunk", cfg.plants_per_chunk.into()),
        ("animals_per_chunk", cfg.animals_per_chunk.into()),
    ] {
        r.details.insert(key.into(), value);
    }
    if let Some(p) = focus {
        for (key, v) in ["focus_x", "focus_y", "focus_z"]
            .into_iter()
            .zip(p.to_array())
        {
            r.details.insert(key.into(), v as u64);
        }
    }
    if let Some(limits) = &limits {
        limits.report(&mut r)?;
    }
    r.memory_bytes = Some(app.world().resource::<ChunkStore>().memory_bytes() as u64);
    let cache = app.world().resource::<noumena_sim::PathCache>();
    let maps = cache.kept().0;
    let bytes = cache
        .maps()
        .map(|(_, m)| m.dense_storage_bytes())
        .sum::<usize>();
    r.details.insert("navigation_maps".into(), maps as u64);
    r.details
        .insert("navigation_dense_bytes".into(), bytes as u64);
    r.details.insert(
        "final_state_hash".into(),
        noumena_sim::world_state_hash(app.world_mut()),
    );
    Ok(r)
}

fn state_counts(app: &bevy_app::App) -> (usize, usize) {
    app.world().resource::<EcologyState>().population_counts()
}
