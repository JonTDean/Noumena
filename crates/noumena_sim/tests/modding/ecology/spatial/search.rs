//! A spatial search a native rule runs, paged, and the records a full scan says it should find.
use bevy_math::IVec3;
use noumena_mod_host::package::Registry;
use noumena_mod_sdk::{
    Bounds, ComponentId, Coord, Host, HostResult,
    abi::Records,
    guest::{Membership, SpatialQuery},
    schema::DefinitionKey,
};
use noumena_sim::ecology::Plant;
use std::sync::{Arc, Mutex};

/// Each record found, as its entity ID and payload.
pub type Found = Arc<Mutex<Vec<(u64, Vec<u8>)>>>;

/// One spatial search, run from `system` and paged `limit` at a time; what it found, and how
/// many records each page held.
#[derive(Clone)]
pub struct Search {
    pub system: &'static str,
    pub component: &'static str,
    pub center: IVec3,
    pub radius: u32,
    pub bounds: Bounds,
    pub edible: bool,
    pub limit: u32,
    pub found: Found,
    pub pages: Arc<Mutex<Vec<usize>>>,
}

impl Search {
    /// Searches `component`'s records within `radius` of `center`, 3 to a page, from `t.m:far`.
    pub fn new(component: &'static str, center: IVec3, radius: u32) -> Self {
        let (min, max) = (
            Coord {
                x: -WIDE,
                y: -WIDE,
                z: -WIDE,
            },
            Coord {
                x: WIDE,
                y: WIDE,
                z: WIDE,
            },
        );
        Self {
            system: "t.m:far",
            component,
            center,
            radius,
            bounds: Bounds { min, max },
            edible: false,
            limit: 3,
            found: Found::default(),
            pages: Arc::default(),
        }
    }

    pub fn found(&self) -> Vec<(u64, Vec<u8>)> {
        self.found.lock().unwrap().clone()
    }

    pub fn pages(&self) -> Vec<usize> {
        self.pages.lock().unwrap().clone()
    }

    /// Whether every page but the last was full, and a cursor led only to records: the host
    /// gives one only while more remain.
    pub fn paged(&self) -> bool {
        let pages = self.pages();
        let Some((&last, full)) = pages.split_last() else {
            return false;
        };
        full.iter().all(|&n| n == self.limit as usize) && (full.is_empty() || last > 0)
    }
}

/// Far beyond any world's edge.
const WIDE: i32 = 1 << 24;

/// Runs `search` through `host`.
pub fn search(host: &dyn Host, search: &Search) -> HostResult<()> {
    let key = DefinitionKey::Name(search.component.into());
    let component = ComponentId(host.definitions(&[key])?[0].as_ref().unwrap().id);
    let [x, y, z] = search.center.to_array();
    let membership = if search.edible {
        Membership::Edible
    } else {
        Membership::All
    };
    let mut after = None;
    loop {
        let query = SpatialQuery {
            component,
            bounds: search.bounds,
            center: Coord { x, y, z },
            radius: search.radius,
            membership,
            after,
            limit: search.limit,
        };
        let batch = host.spatial(&[query])?.swap_remove(0);
        let records = Records::decode(&batch.bytes)?;
        search.pages.lock().unwrap().push(records.iter().len());
        let found = records.iter().map(|r| (r.entity.get(), r.payload.to_vec()));
        search.found.lock().unwrap().extend(found);
        match batch.next {
            Some(next) => after = Some(next),
            _ => return Ok(()),
        }
    }
}

/// Whether `position` lies within `radius` of `center`.
pub fn near(position: IVec3, center: IVec3, radius: u32) -> bool {
    let offsets = position.to_array().into_iter().zip(center.to_array());
    let distance: i128 = offsets
        .map(|(a, b)| (i128::from(a) - i128::from(b)).pow(2))
        .sum();
    distance <= i128::from(radius).pow(2)
}

/// What `search` should find among `plants`, scanning every one: those of its component's
/// species, in its sphere and bounds, and edible if it asks for edible plants, in ID order.
pub fn expected<'a>(
    search: &Search,
    registry: &Registry,
    plants: impl Iterator<Item = (&'a u64, &'a Plant)>,
) -> Vec<(u64, Vec<u8>)> {
    let component = registry.id(search.component).expect("a component");
    let bound = |p: &Plant| {
        registry
            .species(p.species)
            .is_some_and(|s| s.component.0 == component)
    };
    let inside = |p: &Plant| {
        let (min, max, at) = (search.bounds.min, search.bounds.max, p.position);
        let inside = |lo: i32, n: i32, hi: i32| lo <= n && n < hi;
        inside(min.x, at.x, max.x) && inside(min.y, at.y, max.y) && inside(min.z, at.z, max.z)
    };
    let wanted = |p: &Plant| near(p.position, search.center, search.radius) && inside(p);
    (plants.filter(|(_, p)| bound(p) && wanted(p) && (!search.edible || p.biomass > 0)))
        .map(|(&id, p)| (id, super::super::writes::writer::plant_payload(p)))
        .collect()
}
