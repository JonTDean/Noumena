//! Bounded candidate selection. Sparse queries gather IDs from existing deadline/chunk
//! indices, then sort before merging staged writes. Dense queries stream the main ID table.
use crate::ecology::{EcologyState, LifeId};
use bevy_math::IVec3;
use noumena_mod_sdk::{Bounds, Query, schema::SchemaKind};
use noumena_world::ChunkCoord;
use std::{
    cell::Cell,
    collections::BTreeMap,
    ops::Bound::{Excluded, Unbounded},
};

pub(super) fn records<T>(
    table: &BTreeMap<LifeId, T>,
    after: LifeId,
    ids: Option<Vec<LifeId>>,
) -> Box<dyn Iterator<Item = (&LifeId, &T)> + '_> {
    match ids {
        Some(ids) => Box::new(ids.into_iter().filter_map(|id| table.get_key_value(&id))),
        None => Box::new(table.range((Excluded(after), Unbounded))),
    }
}

pub(super) fn select(
    ecology: &EcologyState,
    kind: SchemaKind,
    query: Query,
    visits: Option<&Cell<usize>>,
) -> Option<Vec<LifeId>> {
    let plant = kind == SchemaKind::Plant;
    let population = if plant {
        ecology.plants().len()
    } else {
        ecology.animals().len()
    };
    let cap = (population / 4).clamp(1, 4096);
    let collect = |ids: &mut dyn Iterator<Item = LifeId>| {
        let mut out = Vec::new();
        for (n, id) in ids.enumerate() {
            if let Some(visits) = visits {
                visits.set(visits.get() + 1);
            }
            if n == cap {
                return None;
            }
            if id > query.after.get() {
                out.push(id);
            }
        }
        out.sort_unstable();
        Some(out)
    };
    if let Some(due) = query.due {
        let found = if plant {
            collect(&mut ecology.due_plant_ids(due))
        } else {
            collect(&mut ecology.due_animal_ids(due))
        };
        if found.is_some() {
            return found;
        }
    }
    let chunks = chunks(query.bounds?)?;
    if plant {
        collect(&mut chunks.flat_map(|c| {
            ecology
                .plant_tiles()
                .get(&c)
                .into_iter()
                .flat_map(|b| b.values().copied())
        }))
    } else {
        collect(&mut chunks.flat_map(|c| {
            ecology
                .animal_buckets()
                .get(&c)
                .into_iter()
                .flat_map(|b| b.iter().copied())
        }))
    }
}

fn chunks(bounds: Bounds) -> Option<impl Iterator<Item = ChunkCoord>> {
    let lo = bounds.min;
    let hi = bounds.max;
    let lo = ChunkCoord::of(IVec3::new(lo.x, lo.y, lo.z)).0;
    // Query::validate has checked strictly positive extents on every axis.
    let hi = ChunkCoord::of(IVec3::new(hi.x - 1, hi.y - 1, hi.z - 1)).0;
    let size = (hi - lo + IVec3::ONE).to_array().map(i128::from);
    if size.into_iter().product::<i128>() > 64 {
        return None;
    }
    Some((lo.z..=hi.z).flat_map(move |z| {
        (lo.y..=hi.y).flat_map(move |y| (lo.x..=hi.x).map(move |x| ChunkCoord(IVec3::new(x, y, z))))
    }))
}
