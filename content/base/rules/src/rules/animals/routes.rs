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
