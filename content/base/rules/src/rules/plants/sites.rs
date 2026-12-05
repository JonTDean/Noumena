use crate::chunk;
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult, Membership, SpatialQuery,
    abi::{MAX_RECORDS, Records},
    schema::Plant,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Default)]
pub(super) struct Sites {
    occupied: BTreeSet<Coord>,
    density: BTreeMap<Chunk, usize>,
}

impl Sites {
    pub fn read(
        host: &dyn Host,
        components: &BTreeSet<u32>,
        chunks: &BTreeSet<Chunk>,
        dead: &BTreeSet<EntityId>,
    ) -> HostResult<Self> {
        let mut queue = VecDeque::new();
        // A page per chunk and schema. Continue only chunks that did not fit their first page.
        const PAGE: u32 = 256;
        for &component in components {
            for &c in chunks {
                let min = Coord {
                    x: c.x * 32,
                    y: c.y * 32,
                    z: c.z * 16,
                };
                let max = Coord {
                    x: min.x + 32,
                    y: min.y + 32,
                    z: min.z + 16,
                };
                let center = Coord {
                    x: min.x + 16,
                    y: min.y + 16,
                    z: min.z + 8,
                };
                queue.push_back(SpatialQuery {
                    component: ComponentId(component),
                    bounds: Bounds { min, max },
                    center,
                    radius: 32,
                    membership: Membership::All,
                    after: None,
                    limit: PAGE,
                });
            }
        }
        let mut result = Self::default();
        while !queue.is_empty() {
            let count = queue.len().min(MAX_RECORDS / PAGE as usize);
            let requests = queue.drain(..count).collect::<Vec<_>>();
            let pages = host.spatial(&requests)?;
            for (request, page) in requests.into_iter().zip(pages) {
                for rec in Records::decode(&page.bytes)?.iter() {
                    if !dead.contains(&rec.entity) {
                        let p = Plant::decode(rec.payload)?.position;
                        result.occupied.insert(p);
                        *result.density.entry(chunk(p)).or_default() += 1;
                    }
                }
                if page.next.is_some() {
                    queue.push_back(SpatialQuery {
                        after: page.next,
                        ..request
                    });
                }
            }
        }
        Ok(result)
    }

    pub fn claim(&mut self, at: Coord, cap: u16) -> bool {
        let count = self.density.entry(chunk(at)).or_default();
        if *count >= usize::from(cap) || !self.occupied.insert(at) {
            return false;
        }
        *count += 1;
        true
    }
}
