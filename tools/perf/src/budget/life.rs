//! Population and latency evidence must accompany an imported v0.2 measurement.
use crate::scenario::PerfResult;

pub(super) fn validate(r: &PerfResult) -> Result<(), String> {
    let value = |key: &str| {
        r.details
            .get(key)
            .copied()
            .ok_or_else(|| format!("missing {key}"))
    };
    if r.scenario == "path-cross-level" {
        let n = value("samples")?;
        let total = |keys: [&str; 3]| -> Result<u128, String> {
            let mut total = 0;
            for key in keys {
                let x = value(key)?;
                if x == 0 {
                    return Err(format!("no {key} samples"));
                }
                total += u128::from(x);
            }
            Ok(total)
        };
        let p99 = value("query_p99_ns")?;
        if total(["warm", "cold", "rebuilt"])? != n.into()
            || total(["stairs", "ramp", "drop"])? != n.into()
            || value("cross_chunk")? != n
            || value("min_edges")? <= 1
            || p99 == 0
            || (r.elapsed_ms - p99 as f64 / 1e6).abs() > 1e-9
        {
            return Err("inconsistent route or percentile evidence".into());
        }
        return Ok(());
    }
    let expected = match r.scenario.as_str() {
        "ecology-soak" => [96, 16],
        "animals-10k" => [20_000, 10_000],
        "plants-50k" => [50_000, 0],
        "ecology-combined" => [50_000, 10_000],
        _ => return Ok(()),
    };
    let soak = r.scenario == "ecology-soak";
    if r.ticks == 0
        || value("samples")? != r.ticks
        || !r.elapsed_ms.is_finite()
        || r.elapsed_ms <= 0.
        || !r.ticks_per_second.is_finite()
        || r.ticks_per_second <= 0.
        || (soak && (value("seed")? != 0 || value("warmup_ticks")? != 0))
    {
        return Err("invalid tick sample or soak input".into());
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
        if first != expected
            || lo > first.min(last)
            || hi < first.max(last)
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
    if u128::from(value("initial_last_id")?) + new_ids != value("final_last_id")?.into() {
        return Err("inconsistent lifetime allocation".into());
    }
    Ok(())
}
