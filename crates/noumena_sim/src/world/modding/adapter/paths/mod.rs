//! Paths over the terrain as the open transaction leaves it, each through a domain wholly inside
//! the system's admitted footprint. A domain's map is the engine's own navigation map, built by
//! its own constructor over the committed shapes with the batch's staged tiles standing in, and
//! searched by its own algorithm; the invocation's logical ledger admits it. A domain the batch
//! has not written is the committed terrain's, so its map and searches may be kept and shared.
mod cache;
mod fifo;
mod ledger;
#[cfg(test)]
mod tests;

use super::EngineAdapter;
use bevy_math::IVec3;
pub use cache::PathCache;
use cache::Searched;
use ledger::Domain;
pub(crate) use ledger::Maps;
pub use ledger::PathCaps;
use noumena_mod_sdk::{
    Bounds, Coord, FaultCode, HostError, HostResult, PathOutcome, PathRequest, guest::checks,
};
use noumena_navigation::{MapError, NavigationBounds, NavigationMap, PathError};
use noumena_world::{ChunkCoord, Shape, Tile};
use std::collections::BTreeSet;
use std::sync::Arc;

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

/// A batch's terrain edits, and whether it stages a tile at a position.
type Staged<'a> = (&'a [(Coord, u32)], &'a dyn Fn(Coord) -> bool);

/// Whether no edit staged in `edits` lies in `bounds`, the domain `lo..=hi`: looking at its
/// tiles or the edits, whichever are fewer, so at most the tiles its admission charges.
fn unstaged((edits, staged): Staged, bounds: Bounds, (lo, hi): (IVec3, IVec3)) -> bool {
    let sides = (hi - lo + IVec3::ONE).to_array();
    let volume: u64 = sides
        .map(|side| u64::from(side.unsigned_abs()))
        .iter()
        .product();
    if edits.len() as u64 <= volume {
        return !edits.iter().any(|&(position, _)| bounds.contains(position));
    }
    let row = |y, z| (lo.x..=hi.x).all(move |x| !staged(coord(IVec3::new(x, y, z))));
    (lo.z..=hi.z).all(|z| (lo.y..=hi.y).all(|y| row(y, z)))
}

/// A search's outcome as a mod sees it, within `max_nodes`: the steps after the start, at most
/// `max_steps` of them. A search that took more work ran out of nodes.
fn outcome((route, work): Searched, request: &PathRequest) -> PathOutcome {
    let (max_nodes, max_steps) = (request.max_nodes as usize, request.max_steps);
    let route = if work > max_nodes {
        Err(PathError::BudgetExceeded)
    } else {
        route
    };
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
    /// Each of `requests`' outcome. Every request is checked before any is served, its domain
    /// against the footprint whether its map is held, kept or built.
    pub(super) fn find_paths(&self, requests: &[PathRequest]) -> HostResult<Vec<PathOutcome>> {
        checks::paths(requests)?;
        self.with_maps(requests, |cache, map, request, domain, committed| {
            let (start, goal) = (ivec(request.start), ivec(request.goal));
            let search = (domain, start.to_array(), goal.to_array());
            let searched = committed.then(|| cache.searched(&search)).flatten();
            let searched = searched.unwrap_or_else(|| {
                let searched = map.search(start, goal, request.max_nodes as usize);
                let complete = matches!(searched.0, Ok(_) | Err(PathError::NoRoute));
                if committed && complete && searched.1 > 0 {
                    cache.remember(search, searched.clone());
                }
                searched
            });
            if let Some(probe) = &self.probe {
                probe.search(searched.1.min(request.max_nodes as usize));
            }
            outcome(searched, request)
        })
    }

    /// The already admitted map's direct outgoing edges. As with searches, check the whole
    /// domain before reusing a cached map, and charge a logical miss even when physically warm.
    pub(super) fn find_neighbors(
        &self,
        requests: &[noumena_mod_sdk::NeighborRequest],
    ) -> HostResult<Vec<noumena_mod_sdk::EdgeMask>> {
        checks::neighbor_count(requests.len())?;
        let domains = requests
            .iter()
            .map(|r| PathRequest {
                bounds: r.bounds,
                start: r.start,
                goal: r.start,
                max_steps: 0,
                max_nodes: 0,
            })
            .collect::<Vec<_>>();
        self.with_maps(&domains, |_, map, request, _, _| {
            let mut mask = noumena_mod_sdk::EdgeMask::default();
            map.exits(ivec(request.start), |to| {
                let represented = mask.insert(request.start, coord(to));
                assert!(represented, "navigation edge outside its public mask");
            });
            mask
        })
    }

    fn with_maps<T>(
        &self,
        requests: &[PathRequest],
        mut visit: impl FnMut(&mut PathCache, &NavigationMap, &PathRequest, Domain, bool) -> T,
    ) -> HostResult<Vec<T>> {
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
        if !(domains.iter()).all(|&(_, _, lo, hi)| covers(footprint, lo, hi)) {
            let outside = "path domain outside the footprint";
            return Err(HostError::new(FaultCode::Footprint, outside));
        }
        let generation = txn.terrain_edits().len();
        let staged = |position: IVec3| {
            let staged = txn.terrain_at(coord(position));
            staged.map(|bits| Tile::from_bits(bits).expect("admitted").traversal_shape())
        };
        let (mut maps, mut store) = (self.maps.borrow_mut(), store.borrow_mut());
        let mut cache = self.cache.borrow_mut();
        let mut outcomes = Vec::with_capacity(requests.len());
        let staged_at = |position: Coord| txn.terrain_at(position).is_some();
        let edits: Staged = (txn.terrain_edits(), &staged_at);
        for (request, (domain, volume, lo, hi)) in requests.iter().zip(domains) {
            let (caps, session) = (self.grant.paths, &self.grant.tiles);
            let admitted = maps.admit((domain, volume, generation), caps, session, |limit| {
                let committed = unstaged(edits, request.bounds, (lo, hi));
                let kept = committed.then(|| cache.map(&domain, &store)).flatten();
                if let Some(map) = kept {
                    // As a build would be, within its peak.
                    return (map.peak_bytes() <= limit)
                        .then_some((map, committed))
                        .ok_or(MapError::Memory);
                }
                let bounds = NavigationBounds::clipped(&self.generator, lo, hi)?;
                let overlay: &dyn Fn(IVec3) -> Option<Shape> = match committed {
                    true => &|_| None,
                    false => &staged,
                };
                let generator = &self.generator;
                let built =
                    NavigationMap::build_within(generator, &mut store, bounds, overlay, limit);
                let map = Arc::new(built?);
                if committed {
                    cache.keep(domain, &map);
                }
                Ok((map, committed))
            })?;
            let (map, committed) = admitted;
            outcomes.push(visit(&mut cache, &map, request, domain, committed));
        }
        Ok(outcomes)
    }
}
