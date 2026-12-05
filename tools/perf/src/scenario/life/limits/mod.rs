//! Actual rule footprints, navigation work and changed records across the combined workload.
use super::super::{PerfResult, ScenarioError};
use bevy_ecs::prelude::World;
use noumena_mod_sdk::abi::{MAX_COMMANDS, MAX_FOOTPRINT_CHUNKS, MAX_TICK_FOOTPRINT_CHUNKS};
use noumena_sim::ecology::{Animal, EcologyState, LifeId, Plant};
use noumena_sim::{
    ModDiagnostics, ModProbe, PathCache, PathCaps, world::modding::session::planned_footprints,
};
use std::{
    cell::Cell,
    collections::{BTreeMap, BTreeSet},
};

// Measurements run on the same server thread as the exclusive mod phase.
thread_local! {
    static MAP_WORK: Cell<[u64; 3]> = const { Cell::new([0; 3]) };
}

/// What a tick asks, each the most of any tick, beside its limit.
const ASKS: [&str; 7] = [
    "domain_tiles",
    "map_peak_bytes",
    "working_set_bytes",
    "animal_footprint_chunks",
    "plant_footprint_chunks",
    "tick_footprint_chunks",
    "records_changed",
];

fn limit(ask: &str) -> u64 {
    let caps = PathCaps::default();
    match ask {
        "domain_tiles" => caps.system,
        "map_peak_bytes" => caps.map as u64,
        "working_set_bytes" => caps.working_set as u64,
        "tick_footprint_chunks" => MAX_TICK_FOOTPRINT_CHUNKS as u64,
        "records_changed" => MAX_COMMANDS as u64,
        _ => MAX_FOOTPRINT_CHUNKS as u64,
    }
}

#[derive(Default)]
pub(super) struct Limits {
    footprints: [usize; 3],
    records: (BTreeMap<LifeId, Plant>, BTreeMap<LifeId, Animal>),
    /// Each domain's latest logical bytes, over the run.
    domains: BTreeMap<[[i32; 3]; 2], usize>,
    most: BTreeMap<&'static str, u64>,
}

impl Limits {
    /// Notes what tick `t` asks, before it runs.
    pub fn before(&mut self, world: &mut World, t: u64) -> Result<(), ScenarioError> {
        if !world.contains_resource::<ModProbe>() {
            world.insert_resource(ModProbe {
                allocation_counters: || (0, 0),
                observe: |_, _, w| {
                    let [tiles, map, working] = MAP_WORK.get();
                    MAP_WORK.set([
                        tiles.max(w.domain_tiles),
                        map.max(w.peak_map as u64),
                        working.max(w.peak_working_set as u64),
                    ]);
                },
            });
        }
        let pass = planned_footprints(world, t)?;
        let planned = pass.footprints();
        let count = |name: &str| {
            planned
                .iter()
                .find(|(id, _)| id == name)
                .map_or(0, |(_, v)| v.len())
        };
        let union: BTreeSet<_> = planned
            .iter()
            .flat_map(|(_, chunks)| chunks.iter().map(|c| (c.x, c.y, c.z)))
            .collect();
        self.footprints = [
            count("noumena.base:animals"),
            count("noumena.base:plants"),
            union.len(),
        ];
        MAP_WORK.set([0; 3]);
        let state = world.resource::<EcologyState>();
        self.records = (state.plants().clone(), state.animals().clone());
        Ok(())
    }

    /// Measures actual public rule invocations and the maps retained by the engine.
    pub fn after(&mut self, world: &World) -> Result<(), ScenarioError> {
        if let Some(fault) = world.resource::<ModDiagnostics>().0.front() {
            return Err(format!("public ecology rule failed: {fault}").into());
        }
        let [tiles, peak, working] = MAP_WORK.get();
        for (bounds, map) in world.resource::<PathCache>().maps() {
            self.domains.insert(*bounds, map.logical_bytes());
        }
        let state = world.resource::<EcologyState>();
        let (plants, animals) = &self.records;
        let changed = changes(plants, state.plants()) + changes(animals, state.animals());
        let [animal, plant, union] = self.footprints.map(|v| v as u64);
        self.ask([tiles, peak, working, animal, plant, union, changed as u64]);
        Ok(())
    }

    fn ask(&mut self, asked: [u64; 7]) {
        for (ask, value) in ASKS.into_iter().zip(asked) {
            let most = self.most.entry(ask).or_default();
            *most = (*most).max(value);
        }
    }

    /// Reports the most each tick asked as `max_` details, failing past any limit, and the run's
    /// domains and their bytes.
    pub fn report(&self, r: &mut PerfResult) -> Result<(), ScenarioError> {
        for ask in ASKS {
            let most = self.most.get(ask).copied().unwrap_or_default();
            r.details.insert(format!("max_{ask}"), most);
            if most > limit(ask) {
                let limit = limit(ask);
                return Err(format!("{ask}: a tick asked {most}, past the limit {limit}").into());
            }
        }
        let bytes: usize = self.domains.values().sum();
        r.details
            .insert("run_domains".into(), self.domains.len() as u64);
        r.details.insert("run_domain_bytes".into(), bytes as u64);
        Ok(())
    }
}

/// The records changed, removed or added from `before` to `after`.
fn changes<K: Ord, V: PartialEq>(before: &BTreeMap<K, V>, after: &BTreeMap<K, V>) -> usize {
    let changed = before.iter().filter(|(k, v)| after.get(k) != Some(*v));
    let added = after.keys().filter(|k| !before.contains_key(k));
    changed.count() + added.count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_count_records_changed_removed_and_added() {
        let before = BTreeMap::from([(1, 'a'), (2, 'b'), (3, 'c')]);
        let after = BTreeMap::from([(1, 'a'), (2, 'x'), (4, 'd'), (5, 'e')]);
        assert_eq!(changes(&before, &after), 4);
        assert_eq!(changes(&after, &after), 0);
    }

    #[test]
    fn each_ask_is_held_to_its_design_limit() {
        let design = [1 << 25, 64 << 20, 192 << 20, 4096, 4096, 32_768, 131_072];
        assert_eq!(ASKS.map(limit), design);
    }

    #[test]
    fn a_tick_past_a_limit_fails_the_run() {
        for (i, ask) in ASKS.into_iter().enumerate() {
            let mut asked = [0; 7];
            asked[i] = limit(ask);
            let mut limits = Limits::default();
            // A later, smaller ask leaves the most.
            limits.ask(asked);
            limits.ask([0; 7]);
            let mut r = PerfResult::measured("ecology-limits", 1, Default::default());
            assert!(limits.report(&mut r).is_ok(), "{ask} at its limit");
            assert_eq!(r.details[&format!("max_{ask}")], limit(ask));
            asked[i] += 1;
            limits.ask(asked);
            let refused = limits.report(&mut r).unwrap_err().to_string();
            assert!(refused.starts_with(ask), "{refused}");
        }
    }
}
