use super::super::records::scan;
use crate::{chunk, profile::Catalog};
use noumena_mod_sdk::{Bounds, Chunk, Coord};
use noumena_mod_sdk::{HostResult, PlanHost, schema::Animal};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// Clip a chunk and its food-search halo to the established habitat on all levels.
pub(super) fn domain(p: Coord, radius: u8, habitat: Bounds) -> Bounds {
    let c = chunk(p);
    let halo = i32::from(radius).max(4);
    let axis = |c: i32, size: i32, min: i32, max: i32| {
        let origin = c * size;
        (
            (origin - halo).max(min),
            origin.saturating_add(size + halo).min(max),
        )
    };
    let (x, xx) = axis(c.x, 32, habitat.min.x, habitat.max.x);
    let (y, yy) = axis(c.y, 32, habitat.min.y, habitat.max.y);
    let (z, zz) = axis(c.z, 16, habitat.min.z, habitat.max.z);
    Bounds {
        min: Coord { x, y, z },
        max: Coord {
            x: xx,
            y: yy,
            z: zz,
        },
    }
}

pub(super) fn extend(chunks: &mut BTreeSet<Chunk>, bounds: Bounds) {
    let lo = chunk(bounds.min);
    let hi = chunk(Coord {
        x: bounds.max.x - 1,
        y: bounds.max.y - 1,
        z: bounds.max.z - 1,
    });
    for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
            for z in lo.z..=hi.z {
                chunks.insert(Chunk { x, y, z });
            }
        }
    }
}

pub(in super::super) fn plan(host: &dyn PlanHost, c: &Catalog) -> HostResult<Vec<Chunk>> {
    let Some(habitat) = host.world()?.habitat else {
        return Ok(vec![]);
    };
    let tick = host.context()?.tick;
    let mut domains = BTreeMap::new();
    scan(host, &c.grazer_components, Some(tick), |_, _, bytes| {
        let a = Animal::decode(bytes)?;
        if let Some(p) = c.grazers.get(&a.species.0) {
            let key = (chunk(a.position), p.food_radius);
            domains
                .entry(key)
                .or_insert_with(|| domain(a.position, p.food_radius, habitat));
        }
        Ok(())
    })?;
    let mut chunks = BTreeSet::new();
    for bounds in domains.into_values() {
        extend(&mut chunks, bounds);
    }
    Ok(chunks.into_iter().collect())
}
