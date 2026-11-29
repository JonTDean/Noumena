//! Population and latency evidence must accompany an imported v0.2 measurement.
use crate::scenario::PerfResult;

pub(super) fn validate(r: &PerfResult) -> Result<(), String> {
    let value = |key: &str| observation(r, key);
    if r.scenario == "path-cross-level" {
        return routes(r);
    }
    let expected = match r.scenario.as_str() {
        "ecology-soak" => [96, 16],
        "animals-10k" => [20_000, 10_000],
        "plants-50k" => [50_000, 0],
        "ecology-combined" => [50_000, 10_000],
        _ => return Ok(()),
    };
    let soak = r.scenario == "ecology-soak";
    let warmup = inputs(r, soak)?;
    let implied_rate = 1000.0 * r.ticks as f64 / r.elapsed_ms;
    if r.ticks == 0
        || value("samples")? != r.ticks
        || !r.elapsed_ms.is_finite()
        || r.elapsed_ms <= 0.
        || !r.ticks_per_second.is_finite()
        || r.ticks_per_second <= 0.
    {
        return Err("invalid tick count, duration or throughput".into());
    }
    if !agree(r.ticks_per_second, implied_rate) {
        return Err(format!(
            "reported {} TPS disagrees with {implied_rate} TPS from {} ticks in {} ms",
            r.ticks_per_second, r.ticks, r.elapsed_ms
        ));
    }
    let mut new_ids = 0u128;
    for (kind, expected) in ["plants", "animals"].into_iter().zip(expected) {
        let get = |prefix: &str| value(&format!("{prefix}_{kind}"));
        let (first, last, born, dead) = (
            get("initial")?,
            get("final")?,
            get("births")?,
            get("deaths")?,
        );
        let (lo, hi, active, ambient) = (get("min")?, get("max")?, get("active")?, get("ambient")?);
        let start = get("measured_start")?;
        if !(lo..=hi).contains(&start)
            || (warmup == 0 && start != first)
            || (soak && active != 0)
            || first != expected
            || lo > first.min(last)
            || hi < first.max(last)
            || u128::from(hi) > u128::from(first) + u128::from(born)
            || lo < first.saturating_sub(dead)
            || u128::from(first) + u128::from(born) != u128::from(last) + u128::from(dead)
            || u128::from(active) + u128::from(ambient) != last.into()
            || (soak && (lo == 0 || born == 0 || dead == 0))
            || (!soak && (lo < expected || (expected > 0 && active == 0)))
        {
            return Err(format!(
                "invalid {kind} population, tier or turnover evidence"
            ));
        }
        new_ids += u128::from(born);
    }
    let initial_id = value("initial_last_id")?;
    if initial_id != expected.iter().sum::<u64>()
        || u128::from(initial_id) + new_ids != value("final_last_id")?.into()
    {
        return Err("inconsistent lifetime allocation".into());
    }
    Ok(())
}

fn observation(r: &PerfResult, key: &str) -> Result<u64, String> {
    r.details
        .get(key)
        .copied()
        .ok_or_else(|| format!("missing {key}"))
}

/// JSON round trips and division through milliseconds can differ by a few ULPs.
fn agree(measured: f64, derived: f64) -> bool {
    measured.is_finite()
        && derived.is_finite()
        && (measured - derived).abs() <= 8.0 * f64::EPSILON * derived.abs()
}

fn inputs(r: &PerfResult, soak: bool) -> Result<u64, String> {
    use noumena_sim::ecology::EcologyConfig;
    use noumena_world::WorldConfig;
    let value = |key: &str| observation(r, key);
    let seed = value("seed")?;
    let warmup = value("warmup_ticks")?;
    let side = value("habitat_side")?;
    let messages = value("messages_drained")?;
    let caps = [value("plants_per_chunk")?, value("animals_per_chunk")?];
    let world = WorldConfig::default();
    let origin = [value("habitat_min_x")?, value("habitat_min_y")?];
    value("final_state_hash")?;
    if r.memory_bytes.is_none_or(|bytes| bytes == 0)
        || (value("navigation_maps")? == 0) != (value("navigation_dense_bytes")? == 0)
    {
        return Err("missing or inconsistent populated memory evidence".into());
    }
    if !(1..=512).contains(&side)
        || caps.iter().any(|&cap| cap > u64::from(u16::MAX))
        || (caps[0] == 0 && value("max_plants")? > 0)
        || (caps[1] == 0 && value("max_animals")? > 0)
        || origin
            .into_iter()
            .zip([world.width, world.depth])
            .any(|(min, extent)| u128::from(min) + u128::from(side) > extent.into())
    {
        return Err("invalid habitat bounds or local capacity".into());
    }
    if soak {
        let cfg = EcologyConfig::default();
        if seed != 0
            || warmup != 0
            || messages != 0
            || side != u64::from(cfg.habitat_side)
            || caps
                != [
                    u64::from(cfg.plants_per_chunk),
                    u64::from(cfg.animals_per_chunk),
                ]
        {
            return Err("invalid default headless soak configuration".into());
        }
    } else {
        let focus = [value("focus_x")?, value("focus_y")?];
        if focus
            .into_iter()
            .zip(origin)
            .any(|(p, min)| !(min..min + side).contains(&p))
            || value("focus_z")? >= world.levels.into()
        {
            return Err("scale focus outside populated habitat".into());
        }
        // The protocol emits status every six ticks even when no visible life changes.
        if messages < r.ticks / 6 {
            return Err("missing measured protocol messages".into());
        }
    }
    Ok(warmup)
}

fn routes(r: &PerfResult) -> Result<(), String> {
    let value = |key: &str| observation(r, key);
    value("seed")?;
    let total = |keys: [&str; 3]| -> Result<u128, String> {
        let mut total = 0;
        for key in keys {
            let n = value(key)?;
            if n == 0 {
                return Err(format!("no {key} samples"));
            }
            total += u128::from(n);
        }
        Ok(total)
    };
    let n = value("samples")?;
    let min = value("min_edges")?;
    let p50 = value("query_p50_ns")?;
    let p95 = value("query_p95_ns")?;
    let p99 = value("query_p99_ns")?;
    let builds = u128::from(value("domain_builds")?);
    let first_queries = u128::from(value("cold")?) + u128::from(value("rebuilt")?);
    if r.ticks != 0
        || r.ticks_per_second != 0.0
        || total(["warm", "cold", "rebuilt"])? != n.into()
        || total(["stairs", "ramp", "drop"])? != n.into()
        || value("cross_chunk")? != n
        || min <= 1
        || min > value("max_edges")?
        || !(2..=first_queries).contains(&builds)
        || value("domain_p99_ns")? == 0
        || p50 > p95
        || p95 > p99
        || p99 == 0
        || !agree(r.elapsed_ms, p99 as f64 / 1e6)
    {
        return Err("inconsistent route, domain or percentile evidence".into());
    }
    Ok(())
}
