//! Paths over the terrain as the open transaction leaves it, each through a domain wholly inside
//! the system's admitted footprint. A domain's map is the engine's own navigation map, built by
//! its own constructor over the committed shapes with the batch's staged tiles standing in, and
//! searched by its own algorithm; the invocation's logical ledger admits it.
mod fifo;
mod ledger;

use super::EngineAdapter;
use bevy_math::IVec3;
use ledger::Domain;
pub(crate) use ledger::Maps;
pub use ledger::PathCaps;
use noumena_mod_sdk::{
    Bounds, Coord, FaultCode, HostError, HostResult, PathOutcome, PathRequest, guest::checks,
};
use noumena_navigation::{NavigationBounds, NavigationMap, PathError};
use noumena_world::{ChunkCoord, Tile};
use std::collections::BTreeSet;

fn ivec(position: Coord) -> IVec3 {
    IVec3::new(position.x, position.y, position.z)
}

fn coord(position: IVec3) -> Coord {
    let [x, y, z] = position.to_array();
    Coord { x, y, z }
}

/// A request's domain, its volume in tiles and its inclusive corners. Refused if its bounds are
/// empty, hold more tiles than a map may, or leave out an endpoint.
fn domain(request: &PathRequest) -> HostResult<(Domain, u64, IVec3, IVec3)> {
    let Bounds { min, max } = request.bounds;
    let malformed = |reason: &str| Err(HostError::new(FaultCode::Malformed, reason));
    let sides = [(min.x, max.x), (min.y, max.y), (min.z, max.z)];
    let sides = sides.map(|(lo, hi)| i128::from(hi) - i128::from(lo));
    if sides.iter().any(|&side| side <= 0) {
        return malformed("empty path bounds");
    }
    let volume: i128 = sides.iter().product();
    if volume > NavigationBounds::MAX_TILES as i128 {
        return Err(HostError::new(FaultCode::Limit, "path domain tiles"));
    }
    let bounds = request.bounds;
    if !bounds.contains(request.start) || !bounds.contains(request.goal) {
        return malformed("path endpoints outside the path bounds");
    }
    let domain = [min, max].map(|c| [c.x, c.y, c.z]);
    Ok((domain, volume as u64, ivec(min), ivec(max) - IVec3::ONE))
}

/// Whether every chunk of the tiles `lo..=hi` is in `footprint`.
fn covers(footprint: Option<&BTreeSet<ChunkCoord>>, lo: IVec3, hi: IVec3) -> bool {
    let Some(chunks) = footprint else {
        return false;
    };
    let (a, b) = (ChunkCoord::of(lo).0, ChunkCoord::of(hi).0);
    let row = |y, z| (a.x..=b.x).all(move |x| chunks.contains(&ChunkCoord(IVec3::new(x, y, z))));
    (a.z..=b.z).all(|z| (a.y..=b.y).all(|y| row(y, z)))
}

/// A search's outcome as a mod sees it: the steps after the start, at most `max_steps` of them.
fn outcome(route: Result<Vec<IVec3>, PathError>, max_steps: u32) -> PathOutcome {
    match route {
        Ok(route) => {
            let steps = route.into_iter().skip(1).take(max_steps as usize);
            PathOutcome::Found(steps.map(coord).collect())
        }
        Err(PathError::BudgetExceeded) => PathOutcome::Budget,
        Err(PathError::NoRoute | PathError::InvalidEndpoint(_)) => PathOutcome::Unreachable,
    }
}

impl EngineAdapter {
    /// Each of `requests`' outcome. Every request is checked before any is served; a domain is
    /// checked against the footprint as the ledger admits it, before it is charged.
    pub(super) fn find_paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        checks::paths(requests)?;
        let txn = self.open()?;
        let (Some(store), Some(footprints)) = (&self.terrain, &self.grant.footprints) else {
            return Self::unavailable("path search");
        };
        let invocation = self.invocation.as_ref();
        let footprint = invocation.and_then(|(_, system)| footprints.get(system));
        let domains = requests
            .iter()
            .map(domain)
            .collect::<HostResult<Vec<_>>>()?;
        let generation = txn.terrain_edits().len();
        let staged = |position: IVec3| {
            let staged = txn.terrain_at(coord(position));
            staged.map(|bits| Tile::from_bits(bits).expect("admitted").traversal_shape())
        };
        let (mut maps, mut store) = (self.maps.borrow_mut(), store.borrow_mut());
        let mut outcomes = Vec::with_capacity(requests.len());
        for (request, (domain, volume, lo, hi)) in requests.iter().zip(domains) {
            if !maps.holds(&domain, generation) && !covers(footprint, lo, hi) {
                let outside = "path domain outside the footprint";
                return Err(HostError::new(FaultCode::Footprint, outside));
            }
            let (caps, session) = (self.grant.paths, &self.grant.tiles);
            let map = maps.admit((domain, volume, generation), caps, session, |limit| {
                let bounds = NavigationBounds::clipped(&self.generator, lo, hi)?;
                NavigationMap::build_within(&self.generator, &mut store, bounds, &staged, limit)
            })?;
            let (start, goal) = (ivec(request.start), ivec(request.goal));
            let (route, _) = map.search(start, goal, request.max_nodes as usize);
            outcomes.push(outcome(route, request.max_steps));
        }
        Ok(outcomes)
    }
}
