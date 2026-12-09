//! `living-settlement-1k` v0.5 scale benchmark (`S10` / `T29`):
//! 1,000 pawns, 250 households, 100 institutions, 500 rooms across 4 levels, 100 workshops,
//! 50 powered machines, 20 road vehicles, 10 trains, 10,000 lots, 20,000 directed social edges.

mod fixture;
mod transit;

use super::super::{PerfResult, Scenario, ScenarioError};
use fixture::build_s10_settlement;
use noumena_base_rules::settlement::{QueryCache, SettlementEngine, people::QueuedFact};
use noumena_mod_sdk::schema::settlement::{ColonyId, QueryRequest, QuerySection, SessionId};
use std::time::{Duration, Instant};

pub(in crate::scenario) fn run(
    scenario: &Scenario,
    seed: u64,
) -> Result<PerfResult, ScenarioError> {
    let mut eng = build_s10_settlement(seed);
    // Warmup + measure 5 sustained samples (measuring tick p95, fairness, inspector p95, save load).
    let mut sample_tps = Vec::with_capacity(5);
    let mut tick_us: Vec<u64> = Vec::with_capacity(scenario.ticks as usize);
    let mut total_elapsed = Duration::ZERO;
    for s in 0..5 {
        let start = Instant::now();
        for t in 0..scenario.ticks {
            if t % 16 == 0 {
                let _ = eng.people.push_fact(QueuedFact {
                    event_id: 0,
                    tick: eng.tick,
                    source: (t % 1000) + 1,
                    kind_def: "noumena.base:shared_work".into(),
                    participants: vec![(t % 1000) + 1, ((t + 1) % 1000) + 1],
                    location: None,
                    perception_radius: 0,
                    institution_notice: None,
                    appraisal_hint: 20,
                });
            }
            let ts = Instant::now();
            eng.step_tick();
            if s == 0 {
                tick_us.push(ts.elapsed().as_micros() as u64);
            }
        }
        let dt = start.elapsed();
        total_elapsed += dt;
        sample_tps.push(scenario.ticks as f64 / dt.as_secs_f64().max(f64::EPSILON));
    }
    sample_tps.sort_by(|a, b| a.total_cmp(b));
    tick_us.sort_unstable();
    let median_tps = sample_tps[2];
    let p95_us = tick_us[(tick_us.len() * 95 / 100).min(tick_us.len() - 1)];

    // Inspector 128-row local query timing (budget <= 100 ms p95, <= 64 KiB).
    let mut cache = QueryCache::default();
    let q_start = Instant::now();
    let page = cache
        .query(
            &eng,
            &QueryRequest {
                session: SessionId(1),
                colony: ColonyId(1),
                subject: None,
                section: QuerySection::Dossier,
                cursor: None,
                limit: 128,
                known_revision: None,
            },
        )
        .map_err(|e| format!("inspector query: {e:?}"))?;
    let inspector_us = q_start.elapsed().as_micros() as u64;

    // Warm save round-trip timing (budget <= 5,000 ms).
    let save_bytes = postcard::to_stdvec(&eng)?;
    let load_start = Instant::now();
    let _: SettlementEngine = postcard::from_bytes(&save_bytes)?;
    let warm_load_ms = load_start.elapsed().as_millis() as u64;

    // Decision fairness check: max gap across all 1,000 pawns <= 120 ticks.
    let max_decision_age = eng
        .people
        .pawns
        .values()
        .map(|p| eng.tick.saturating_sub(p.last_decision_tick))
        .max()
        .unwrap_or(0);

    let mut result = PerfResult::measured(scenario.name, scenario.ticks * 5, total_elapsed);
    result.ticks_per_second = median_tps;
    result.details.insert("p95_tick_us".into(), p95_us);
    result
        .details
        .insert("inspector_128_us".into(), inspector_us);
    result
        .details
        .insert("inspector_rows".into(), page.rows.len() as u64);
    result.details.insert("warm_load_ms".into(), warm_load_ms);
    result
        .details
        .insert("max_decision_age".into(), max_decision_age);
    result.details.insert(
        "rooms_settled".into(),
        eng.places.room_index.rooms.len() as u64,
    );
    result
        .details
        .insert("lots_active".into(), eng.economy.lots.len() as u64);
    result
        .details
        .insert("edges_active".into(), eng.people.edges.len() as u64);
    result
        .details
        .insert("facts_processed".into(), eng.people.facts_processed_total);

    if p95_us > 16_670 {
        return Err(format!("p95 tick {p95_us} us exceeds 16.67 ms budget").into());
    }
    if max_decision_age > 120 {
        return Err(format!("decision fairness gap {max_decision_age} > 120 ticks").into());
    }
    Ok(result)
}
