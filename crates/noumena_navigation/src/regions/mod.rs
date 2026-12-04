//! Maximal cardinally connected components within one world chunk and absolute level.
//! Every inter-component movement has a directed portal with both real tile endpoints.
mod refine;
use crate::map::{CARDINAL, Charged, Meter};
use crate::{MapError, NavigationMap};
use bevy_math::IVec3;
use noumena_world::{CHUNK_SIZE_XY, ChunkCoord};

const UNASSIGNED: u32 = u32::MAX;
/// The most tiles one component holds: a chunk's slice of one level.
const AREA: usize = (CHUNK_SIZE_XY * CHUNK_SIZE_XY) as usize;

#[derive(Debug, Default)]
pub(crate) struct Regions {
    labels: Vec<u32>,
    pub nodes: Vec<Region>,
}

#[derive(Debug)]
pub(crate) struct Region {
    anchor: IVec3,
    pub portals: Vec<Portal>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Portal {
    pub from: IVec3,
    pub to: IVec3,
    pub destination: usize,
}

impl Charged for Region {
    const BYTES: usize = 40;
}

impl Charged for Portal {
    const BYTES: usize = 32;
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<Region>() == Region::BYTES && size_of::<Portal>() == Portal::BYTES);

impl Regions {
    /// Labels `map`'s components and links them, charging `meter` for all it holds. The search
    /// stack, each component's tiles at most, is held only as the components are labelled.
    pub fn build(map: &NavigationMap, meter: &mut Meter) -> Result<Self, MapError> {
        meter.hold::<u32>(map.tiles.len())?;
        let mut regions = Self {
            labels: vec![UNASSIGNED; map.tiles.len()],
            nodes: Vec::new(),
        };
        meter.hold::<IVec3>(AREA)?;
        let mut stack = Vec::with_capacity(AREA);
        for pos in map.bounds.positions() {
            if map.is_walkable(pos) && regions.labels[map.bounds.index(pos)] == UNASSIGNED {
                let id = regions.nodes.len() as u32;
                let chunk = ChunkCoord::of(pos);
                let region = Region {
                    anchor: pos,
                    portals: Vec::new(),
                };
                meter.push(&mut regions.nodes, region)?;
                stack.push(pos);
                regions.labels[map.bounds.index(pos)] = id;
                while let Some(p) = stack.pop() {
                    for step in CARDINAL {
                        let next = p + step;
                        if ChunkCoord::of(next) != chunk || !map.is_walkable(next) {
                            continue;
                        }
                        let label = &mut regions.labels[map.bounds.index(next)];
                        if *label == UNASSIGNED {
                            *label = id;
                            stack.push(next);
                        }
                    }
                }
            }
        }
        drop(stack);
        meter.release::<IVec3>(AREA);
        for pos in map.bounds.positions() {
            let Some(id) = regions.at(map, pos) else {
                continue;
            };
            let mut linked = Ok(());
            map.exits(pos, |to| {
                let destination = regions.labels[map.bounds.index(to)] as usize;
                if destination != id && linked.is_ok() {
                    let portal = Portal {
                        from: pos,
                        to,
                        destination,
                    };
                    linked = meter.push(&mut regions.nodes[id].portals, portal);
                }
            });
            linked?;
        }
        // Ramp descent and a one-level drop may describe the same movement.
        for node in &mut regions.nodes {
            node.portals.sort_unstable_by_key(|p| {
                (
                    p.destination,
                    map.bounds.index(p.from),
                    map.bounds.index(p.to),
                )
            });
            node.portals.dedup();
        }
        Ok(regions)
    }

    pub(super) fn label_bytes(&self) -> usize {
        self.labels.capacity() * size_of::<u32>()
    }

    pub fn at(&self, map: &NavigationMap, pos: IVec3) -> Option<usize> {
        if !map.bounds.contains(pos) {
            return None;
        }
        let label = self.labels[map.bounds.index(pos)];
        (label != UNASSIGNED).then_some(label as usize)
    }
}

impl NavigationMap {
    /// The component's least tile in (z,y,x) order, stable for a fixed snapshot.
    pub fn region_at(&self, pos: IVec3) -> Option<IVec3> {
        self.regions
            .at(self, pos)
            .map(|id| self.regions.nodes[id].anchor)
    }

    /// Directed portal endpoint pairs leaving the region containing the supplied tile.
    pub fn portals_from(&self, pos: IVec3) -> impl Iterator<Item = (IVec3, IVec3)> + '_ {
        self.regions.at(self, pos).into_iter().flat_map(|id| {
            self.regions.nodes[id]
                .portals
                .iter()
                .map(|p| (p.from, p.to))
        })
    }
}
