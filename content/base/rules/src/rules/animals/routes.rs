use noumena_mod_sdk::{
    Bounds, Coord, EdgeMask, Host, HostResult, NeighborRequest, PathOutcome, PathRequest,
    abi::{MAX_PATHS, MAX_RECORDS},
};
use std::collections::{BTreeMap, BTreeSet};

/// Search results over the same terrain can be reused as animals change food and density.
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub(super) struct Route(Coord, Coord, Coord, Coord, u32);
impl Route {
    pub fn new(bounds: Bounds, start: Coord, goal: Coord, budget: u32) -> Self {
        Self(bounds.min, bounds.max, start, goal, budget)
    }
    fn request(self) -> PathRequest {
        PathRequest {
            bounds: Bounds {
                min: self.0,
                max: self.1,
            },
            start: self.2,
            goal: self.3,
            max_nodes: self.4,
            max_steps: 1,
        }
    }
}
#[derive(Default)]
pub(super) struct Routes(BTreeMap<Route, Option<Coord>>);
impl Routes {
    /// Gather the first reachable candidate across the cohort in waves. When several grazers
    /// compete for a plant, also prepare a reachable alternative before the ID-ordered bites.
    pub fn for_food(
        host: &dyn Host,
        due: &mut BTreeMap<noumena_mod_sdk::EntityId, super::Due>,
        food: &super::food::Food,
    ) -> HostResult<Self> {
        let mut routes = Self::default();
        let mut demand = BTreeMap::new();
        for d in due.values() {
            if let Some(&id) = d.candidates.first() {
                *demand.entry(id).or_insert(0usize) += 1;
            }
            // A tile with a legal outgoing edge is standable, so its route to itself is empty.
            if d.edges.bits() != 0 {
                routes.0.insert(d.route(d.a.position), Some(d.a.position));
            }
        }
        let mut pending = due
            .values_mut()
            .filter(|d| !d.candidates.is_empty())
            .map(|d| {
                let count = 1 + usize::from(demand[&d.candidates[0]] > 1);
                (d, 0, count)
            })
            .collect::<Vec<_>>();
        while !pending.is_empty() {
            let mut needed = BTreeSet::new();
            pending.retain_mut(|(d, index, remaining)| {
                loop {
                    let Some(id) = d.candidates.get(*index) else {
                        if d.extend_food(food) {
                            continue;
                        }
                        return false;
                    };
                    let key = d.route(food.plants[id].1.position);
                    let Some(next) = routes.0.get(&key) else {
                        needed.insert(key);
                        return true;
                    };
                    *index += 1;
                    if next.is_some() {
                        *remaining -= 1;
                        if *remaining == 0 {
                            return false;
                        }
                    }
                }
            });
            routes.prepare(host, needed)?;
        }
        Ok(routes)
    }
    pub fn prepare(&mut self, host: &dyn Host, keys: BTreeSet<Route>) -> HostResult<()> {
        let keys = keys.into_iter().collect::<Vec<_>>();
        for page in keys.chunks(MAX_PATHS) {
            let requests = page.iter().map(|r| r.request()).collect::<Vec<_>>();
            for (&key, result) in page.iter().zip(host.paths(&requests)?) {
                let next = match result {
                    PathOutcome::Found(path) => Some(path.first().copied().unwrap_or(key.2)),
                    _ => None,
                };
                self.0.insert(key, next);
            }
        }
        Ok(())
    }
    pub fn step(&mut self, host: &dyn Host, key: Route) -> HostResult<Option<Coord>> {
        if !self.0.contains_key(&key) {
            self.prepare(host, BTreeSet::from([key]))?;
        }
        Ok(self.0[&key])
    }
}
pub(super) fn edges(host: &dyn Host, starts: &[(Bounds, Coord)]) -> HostResult<Vec<EdgeMask>> {
    let mut result = Vec::with_capacity(starts.len());
    for page in starts.chunks(MAX_RECORDS) {
        let req = page
            .iter()
            .map(|&(bounds, start)| NeighborRequest { bounds, start })
            .collect::<Vec<_>>();
        result.extend(host.neighbors(&req)?);
    }
    Ok(result)
}
pub(super) fn wander(at: Coord, mask: EdgeMask, roll: u64, fits: impl Fn(Coord) -> bool) -> Coord {
    let axes = [(1, 0), (0, 1), (-1, 0), (0, -1), (0, 0)];
    for i in 0..5 {
        let (dx, dy) = axes[((roll % 5) as usize + i) % 5];
        for dz in [0, 1, -1, -2, -3, -4] {
            let next = Coord {
                x: at.x + dx,
                y: at.y + dy,
                z: at.z + dz,
            };
            if mask.contains(at, next) && fits(next) {
                return next;
            }
        }
    }
    at
}
