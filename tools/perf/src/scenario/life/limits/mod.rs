//! What the combined ecology would ask of the mod limits were its rules mods, tick by tick: the
//! due animals' navigation domains, their tiles and their maps' logical and peak bytes; the
//! terrain chunks the plants and the animals read; and the plant and animal records a tick
//! changes, each a command at least. A run past any of the design's limits fails. The domains
//! the run's maps cover, and their bytes, are reported beside the kept maps' caps, which bound
//! a cache rather than refuse a rule.
use super::super::{PerfResult, ScenarioError};
use bevy_ecs::prelude::World;
use noumena_mod_sdk::abi::{MAX_COMMANDS, MAX_FOOTPRINT_CHUNKS, MAX_TICK_FOOTPRINT_CHUNKS};
use noumena_navigation::NavigationBounds;
use noumena_sim::PathCaps;
use noumena_sim::ecology::{
    Animal, AnimalNavigation, EcologyConfig, EcologyState, LifeId, Plant, due_navigation,
};
use noumena_world::ChunkCoord;
use std::collections::{BTreeMap, BTreeSet};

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
    due: BTreeMap<ChunkCoord, NavigationBounds>,
    plant_chunks: BTreeSet<ChunkCoord>,
    records: (BTreeMap<LifeId, Plant>, BTreeMap<LifeId, Animal>),
    /// Each domain's latest logical bytes, over the run.
    domains: BTreeMap<ChunkCoord, usize>,
    most: BTreeMap<&'static str, u64>,
}

impl Limits {
    /// Notes what tick `t` asks, before it runs.
    pub fn before(&mut self, world: &World, t: u64) -> Result<(), ScenarioError> {
        let state = world.resource::<EcologyState>();
        self.due = due_navigation(world, t)?;
        self.plant_chunks = state.plant_required_chunks(t, world.resource::<EcologyConfig>());
        self.records = (state.plants().clone(), state.animals().clone());
        Ok(())
    }

    /// Measures the tick just run.
    pub fn after(&mut self, world: &World) -> Result<(), ScenarioError> {
        let navigation = world.resource::<AnimalNavigation>();
        let (mut tiles, mut working, mut peak) = (0, 0, 0);
        let mut chunks = BTreeSet::new();
        for (&origin, &bounds) in &self.due {
            let map = navigation
                .map(origin)
                .ok_or("a due animal's map is missing")?;
            tiles += bounds.volume();
            working += map.logical_bytes();
            peak = peak.max(map.peak_bytes());
            chunks.extend(bounds.required_chunks());
            self.domains.insert(origin, map.logical_bytes());
        }
        let animal = chunks.len();
        chunks.extend(self.plant_chunks.iter().copied());
        let state = world.resource::<EcologyState>();
        let (plants, animals) = &self.records;
        let changed = changes(plants, state.plants()) + changes(animals, state.animals());
        let asked = [
            tiles,
            peak,
            working,
            animal,
            self.plant_chunks.len(),
            chunks.len(),
            changed,
        ];
        self.ask(asked.map(|value| value as u64));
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
