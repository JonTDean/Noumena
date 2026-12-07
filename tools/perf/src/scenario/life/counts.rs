use super::{PerfResult, ScenarioError};
use noumena_sim::ecology::{EcologyConfig, EcologyState};
use noumena_world::ChunkCoord;
use std::{
    collections::BTreeMap,
    ops::Bound::{Excluded, Unbounded},
};

pub(super) struct Counts {
    initial: [usize; 2],
    current: [usize; 2],
    min: [usize; 2],
    max: [usize; 2],
    births: [usize; 2],
    deaths: [usize; 2],
    initial_id: u64,
    last: u64,
}
impl Counts {
    pub fn new(s: &EcologyState) -> Self {
        let n = [s.plants().len(), s.animals().len()];
        Self {
            initial: n,
            current: n,
            min: n,
            max: n,
            births: [0; 2],
            deaths: [0; 2],
            initial_id: s.last_id(),
            last: s.last_id(),
        }
    }
    pub fn observe(&mut self, s: &EcologyState) -> Result<(), ScenarioError> {
        let n = [s.plants().len(), s.animals().len()];
        let mut born = [0, 0];
        if s.last_id() != self.last {
            let range = (Excluded(self.last), Unbounded);
            born = [
                s.plants().range(range).count(),
                s.animals().range(range).count(),
            ];
            if s.last_id() - self.last != (born[0] + born[1]) as u64 {
                return Err("unaccounted birth IDs".into());
            }
        }
        for i in 0..2 {
            self.deaths[i] += (self.current[i] + born[i])
                .checked_sub(n[i])
                .ok_or("unaccounted population increase")?;
            self.births[i] += born[i];
            self.min[i] = self.min[i].min(n[i]);
            self.max[i] = self.max[i].max(n[i]);
        }
        self.last = s.last_id();
        self.current = n;
        Ok(())
    }
    pub fn report(self, r: &mut PerfResult, soak: bool) -> Result<(), ScenarioError> {
        for (i, kind) in ["plants", "animals"].into_iter().enumerate() {
            if soak && (self.min[i] == 0 || self.births[i] == 0 || self.deaths[i] == 0) {
                return Err(format!(
                    "{kind} turnover failed: min {}, births {}, deaths {}",
                    self.min[i], self.births[i], self.deaths[i]
                )
                .into());
            }
            for (key, v) in [
                ("initial", self.initial[i]),
                ("final", self.current[i]),
                ("min", self.min[i]),
                ("max", self.max[i]),
                ("births", self.births[i]),
                ("deaths", self.deaths[i]),
            ] {
                r.details.insert(format!("{key}_{kind}"), v as u64);
            }
        }
        r.details.insert("initial_last_id".into(), self.initial_id);
        r.details.insert("final_last_id".into(), self.last);
        Ok(())
    }
}

/// Audit authoritative records after every soak tick, including chunk-local capacity.
pub(super) fn check_bounds(s: &EcologyState, cfg: &EcologyConfig) -> Result<(), ScenarioError> {
    let habitat = s.habitat().ok_or("missing habitat")?;
    let mut chunks = BTreeMap::<_, [usize; 2]>::new();
    for (kind, p) in s
        .plants()
        .values()
        .map(|p| (0, p.position))
        .chain(s.animals().values().map(|a| (1, a.position)))
    {
        let local = &mut chunks.entry(ChunkCoord::of(p)).or_default()[kind];
        *local += 1;
        if !habitat.contains(p.truncate())
            || *local > usize::from([cfg.plants_per_chunk, cfg.animals_per_chunk][kind])
        {
            return Err(format!("habitat or capacity violation at {p:?}").into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn per_tick_audit_detects_an_overfull_chunk_in_a_real_population() {
        let app = noumena_server::build_fresh_server_app(&Default::default()).unwrap();
        let s = app.world().resource::<EcologyState>();
        let mut cfg = app.world().resource::<EcologyConfig>().clone();
        assert!(check_bounds(s, &cfg).is_ok());
        cfg.plants_per_chunk = 1;
        assert!(check_bounds(s, &cfg).is_err());
    }
}
