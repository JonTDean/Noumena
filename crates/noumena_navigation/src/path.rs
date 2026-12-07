use std::collections::{HashMap, VecDeque};
use std::fmt;

use crate::{NavigationMap, regions::Portal};
use bevy_math::IVec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    InvalidEndpoint(IVec3),
    NoRoute,
    BudgetExceeded,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEndpoint(p) => write!(f, "invalid navigation endpoint {p}"),
            Self::NoRoute => f.write_str("no route in the navigation domain"),
            Self::BudgetExceeded => f.write_str("navigation expansion budget exhausted"),
        }
    }
}
impl std::error::Error for PathError {}

type Route = Result<Vec<IVec3>, PathError>;
type Endpoints = (IVec3, IVec3);

/// Retain complete results only. Every hit charges the work of the original search.
#[derive(Debug, Default)]
pub(crate) struct RouteCache {
    entries: HashMap<Endpoints, (usize, Route)>,
    fifo: VecDeque<Endpoints>,
}

impl RouteCache {
    fn remember(&mut self, key: Endpoints, work: usize, route: &Route) {
        if route.as_ref().is_ok_and(|path| path.len() > 4096) {
            return;
        }
        if self.fifo.len() == 64 {
            self.entries
                .remove(&self.fifo.pop_front().expect("full route cache"));
        }
        self.fifo.push_back(key);
        self.entries.insert(key, (work, route.clone()));
    }
}

pub(crate) struct Budget(pub usize);
impl Budget {
    pub fn expand(&mut self) -> Result<(), PathError> {
        self.0 = self.0.checked_sub(1).ok_or(PathError::BudgetExceeded)?;
        Ok(())
    }
}

impl NavigationMap {
    pub const DEFAULT_BUDGET: usize = 65_536;

    /// Returns both endpoints and every intervening standing waypoint.
    pub fn find_path(&mut self, start: IVec3, goal: IVec3) -> Route {
        self.find_path_with_budget(start, goal, Self::DEFAULT_BUDGET)
    }

    /// One logical expansion per dequeued region or local tile. A valid stationary route costs zero.
    /// A route found or refused within budget is remembered, and a later request for it charged
    /// the original search's work.
    pub fn find_path_with_budget(&mut self, start: IVec3, goal: IVec3, limit: usize) -> Route {
        let key = (start, goal);
        // Only searched routes between standing endpoints are remembered, and a snapshot never
        // changes, so a remembered route needs no endpoint check.
        if let Some((work, route)) = self.routes.entries.get(&key) {
            return if *work <= limit {
                route.clone()
            } else {
                Err(PathError::BudgetExceeded)
            };
        }
        let (route, work) = self.search(start, goal, limit);
        let searched = !matches!(
            route,
            Err(PathError::BudgetExceeded | PathError::InvalidEndpoint(_))
        );
        if start != goal && searched {
            self.routes.remember(key, work, &route);
        }
        route
    }

    /// The route [`Self::find_path_with_budget`] finds, and the expansions its search took,
    /// neither consulting nor filling the map's remembered routes.
    pub fn search(&self, start: IVec3, goal: IVec3, limit: usize) -> (Route, usize) {
        let ends = (self.regions.at(self, start)).ok_or(PathError::InvalidEndpoint(start));
        let ends = ends.and_then(|origin| {
            let destination = self.regions.at(self, goal);
            Ok((origin, destination.ok_or(PathError::InvalidEndpoint(goal))?))
        });
        let (origin, destination) = match ends {
            Ok(ends) => ends,
            Err(refused) => return (Err(refused), 0),
        };
        if start == goal {
            return (Ok(vec![start]), 0);
        }
        let mut budget = Budget(limit);
        let route = self.route(start, goal, origin, destination, &mut budget);
        (route, limit - budget.0)
    }

    fn route(
        &self,
        start: IVec3,
        goal: IVec3,
        origin: usize,
        destination: usize,
        budget: &mut Budget,
    ) -> Route {
        let portals = self.corridor(origin, destination, goal, budget)?;
        let mut path = vec![start];
        let mut here = start;
        for portal in portals {
            self.refine(here, portal.from, budget, &mut path)?;
            path.push(portal.to);
            here = portal.to;
        }
        self.refine(here, goal, budget, &mut path)?;
        Ok(path)
    }

    /// Uniform-cost region traversal. Each component is connected by construction, so every
    /// selected portal can be reached from its predecessor by cardinal refinement in that region.
    /// It queues no region past the first the budget cannot expand: that one keeps running out
    /// an answer of `BudgetExceeded`, and the regions behind it could never be expanded, so the
    /// search holds at most one region more than its budget.
    fn corridor(
        &self,
        origin: usize,
        destination: usize,
        goal: IVec3,
        budget: &mut Budget,
    ) -> Result<Vec<Portal>, PathError> {
        if origin == destination {
            return Ok(Vec::new());
        }
        let mut visited = HashMap::from([(origin, None)]);
        let mut queue = VecDeque::from([origin]);
        while let Some(id) = queue.pop_front() {
            budget.expand()?;
            if id == destination {
                let mut portals = Vec::new();
                let mut at = id;
                while let Some((previous, portal)) = visited[&at] {
                    portals.push(portal);
                    at = previous;
                }
                portals.reverse();
                return Ok(portals);
            }
            let outgoing = &self.regions.nodes[id].portals;
            for group in outgoing.chunk_by(|a, b| a.destination == b.destination) {
                if queue.len() > budget.0 {
                    break;
                }
                let next = group[0].destination;
                if let std::collections::hash_map::Entry::Vacant(slot) = visited.entry(next) {
                    // Equal-distance ties retain canonical row-major endpoint order.
                    let portal = *group
                        .iter()
                        .min_by_key(|p| p.to.manhattan_distance(goal))
                        .unwrap();
                    slot.insert(Some((id, portal)));
                    queue.push_back(next);
                }
            }
        }
        Err(PathError::NoRoute)
    }
}
