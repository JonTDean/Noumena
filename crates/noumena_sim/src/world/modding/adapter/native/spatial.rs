//! Spatial queries over the ecology's records as the open transaction leaves them: the records
//! of species bound to a plant- or animal-kind component inside a closed sphere and half-open,
//! nonempty bounds, in ID order after the cursor, paged as any query; edible plants are those
//! holding food. Committed candidates come from the ecology's spatial buckets, unless the
//! transaction stages their ID; staged records are judged by their staged position. Every
//! bucket probe, committed candidate and staged record examined is charged to the work ledger
//! before it is made, and only a page's worth of IDs is kept.
use super::super::work::Ledger;
use super::reads::{animal_record, coord, entity, plant_record};
use crate::ecology::{EcologyState, LifeId};
use bevy_math::IVec3;
use noumena_mod_host::{package::Registry, storage::Transaction};
use noumena_mod_sdk::{
    Batch, Bounds, EntityId, FaultCode, HostError, HostResult,
    abi::{Record, encode_records},
    guest::{Membership, SpatialQuery},
    schema::{Animal, Plant, SchemaKind},
};
use noumena_world::ChunkCoord;
use std::collections::{BTreeMap, BTreeSet};

/// A spatial bucket's IDs.
trait Bucket {
    fn ids(&self) -> impl Iterator<Item = LifeId>;
}

impl Bucket for BTreeSet<LifeId> {
    fn ids(&self) -> impl Iterator<Item = LifeId> {
        self.iter().copied()
    }
}

impl Bucket for BTreeMap<usize, LifeId> {
    fn ids(&self) -> impl Iterator<Item = LifeId> {
        self.values().copied()
    }
}

/// Visits each ID in `buckets` within the chunk box `lo..=hi`, probing whichever is fewer: the
/// box's chunks or the occupied buckets. Each probe and each ID is charged as it is visited.
fn visit<B: Bucket>(
    buckets: &BTreeMap<ChunkCoord, B>,
    (lo, hi): (IVec3, IVec3),
    ledger: &mut Ledger<'_>,
    mut each: impl FnMut(LifeId),
) -> HostResult<()> {
    let mut ids = |bucket: &B, ledger: &mut Ledger<'_>| -> HostResult<()> {
        for id in bucket.ids() {
            ledger.charge(1)?;
            each(id);
        }
        Ok(())
    };
    let side = (hi - lo + IVec3::ONE).to_array().map(|n| n as u128);
    if side.iter().product::<u128>() <= buckets.len() as u128 {
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    ledger.charge(1)?;
                    if let Some(bucket) = buckets.get(&ChunkCoord(IVec3::new(x, y, z))) {
                        ids(bucket, ledger)?;
                    }
                }
            }
        }
    } else {
        for (chunk, bucket) in buckets {
            ledger.charge(1)?;
            if chunk.0.cmpge(lo).all() && chunk.0.cmple(hi).all() {
                ids(bucket, ledger)?;
            }
        }
    }
    Ok(())
}

/// Whether `position` lies in `query`'s sphere and bounds.
fn within(query: &SpatialQuery, position: IVec3) -> bool {
    let center = [query.center.x, query.center.y, query.center.z];
    let offsets = position.to_array().into_iter().zip(center);
    let distance: i128 = offsets
        .map(|(a, b)| (i128::from(a) - i128::from(b)).pow(2))
        .sum();
    distance <= i128::from(query.radius).pow(2) && query.bounds.contains(coord(position))
}

/// The chunk box holding every tile in both `query`'s sphere and bounds, if any.
fn chunk_box(query: &SpatialQuery) -> Option<(IVec3, IVec3)> {
    let (c, b, r) = (query.center, query.bounds, i64::from(query.radius));
    let axis = |center: i32, min: i32, max: i32| {
        let lo = (i64::from(center) - r).max(i64::from(min));
        let hi = (i64::from(center) + r).min(i64::from(max) - 1);
        (lo <= hi).then_some((lo as i32, hi as i32))
    };
    let (x, y, z) = (
        axis(c.x, b.min.x, b.max.x)?,
        axis(c.y, b.min.y, b.max.y)?,
        axis(c.z, b.min.z, b.max.z)?,
    );
    let lo = ChunkCoord::of(IVec3::new(x.0, y.0, z.0)).0;
    Some((lo, ChunkCoord::of(IVec3::new(x.1, y.1, z.1)).0))
}

/// Answers `query` over the ecology's records as `staged` leaves them.
pub(in super::super) fn spatial(
    ecology: Option<&EcologyState>,
    staged: &Transaction,
    registry: &Registry,
    query: &SpatialQuery,
    ledger: &mut Ledger<'_>,
) -> HostResult<Batch> {
    let unknown = || HostError::new(FaultCode::InvalidId, "not a plant or animal component");
    let (_, schema) = registry.component(query.component).ok_or_else(unknown)?;
    let plants = match schema.kind {
        SchemaKind::Plant => true,
        SchemaKind::Animal => false,
        SchemaKind::Opaque => return Err(unknown()),
    };
    let edible = query.membership == Membership::Edible;
    if edible && !plants {
        return Err(HostError::new(
            FaultCode::Malformed,
            "edible membership is for plants",
        ));
    }
    let Bounds { min, max } = query.bounds;
    if min.x >= max.x || min.y >= max.y || min.z >= max.z {
        return Err(HostError::new(FaultCode::Malformed, "empty search bounds"));
    }
    let (after, limit) = (query.after.map_or(0, |id| id.get()), query.limit as usize);
    // The page so far: each ID kept, with its staged payload or none for a committed record.
    let mut page: BTreeMap<LifeId, Option<&[u8]>> = BTreeMap::new();
    let mut keep = |id: LifeId, payload| {
        if id > after {
            page.insert(id, payload);
            if page.len() > limit + 1 {
                page.pop_last();
            }
        }
    };
    for (entity, payload) in staged.staged(query.component) {
        ledger.charge(1)?;
        let Some(payload) = payload else { continue };
        const VALID: &str = "validated against its schema";
        let (position, food) = match plants {
            true => Plant::decode(payload)
                .map(|p| (p.position, p.biomass > 0))
                .expect(VALID),
            false => Animal::decode(payload)
                .map(|a| (a.position, true))
                .expect(VALID),
        };
        let position = IVec3::new(position.x, position.y, position.z);
        if within(query, position) && (food || !edible) {
            keep(entity.get(), Some(payload));
        }
    }
    let bound = |species| {
        registry
            .species(species)
            .is_some_and(|s| s.component == query.component)
    };
    if let (Some(ecology), Some(chunks)) = (ecology, chunk_box(query)) {
        let mut candidate = |id: LifeId| {
            let (species, position) = match plants {
                true => ecology.plants().get(&id).map(|p| (p.species, p.position)),
                false => ecology.animals().get(&id).map(|a| (a.species, a.position)),
            }
            .expect("an indexed record");
            let touched = EntityId::new(id).is_ok_and(|e| staged.stages(query.component, e));
            if !touched && bound(species) && within(query, position) {
                keep(id, None);
            }
        };
        match (plants, edible) {
            (true, false) => visit(ecology.plant_tiles(), chunks, ledger, &mut candidate)?,
            (true, true) => visit(ecology.edible_buckets(), chunks, ledger, &mut candidate)?,
            (false, _) => visit(ecology.animal_buckets(), chunks, ledger, &mut candidate)?,
        }
    }
    let next = (page.len() > limit).then(|| page.keys().nth(limit - 1).copied());
    let mut payloads = Vec::with_capacity(limit.min(page.len()));
    for (&id, payload) in page.iter().take(limit) {
        let payload = match (payload, ecology) {
            (Some(staged), _) => staged.to_vec(),
            (None, Some(ecology)) if plants => plant_record(&ecology.plants()[&id]).to_vec(),
            (None, Some(ecology)) => animal_record(&ecology.animals()[&id])?.to_vec(),
            (None, None) => unreachable!("committed records come from the ecology"),
        };
        payloads.push((entity(id)?, payload));
    }
    let records: Vec<_> = (payloads.iter())
        .map(|(entity, payload)| Record {
            entity: *entity,
            payload,
        })
        .collect();
    let bytes = encode_records(query.component, schema.version, &records)?;
    let next = next.flatten().map(entity).transpose()?;
    Ok(Batch { bytes, next })
}
