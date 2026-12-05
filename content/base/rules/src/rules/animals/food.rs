use super::super::records::{Edit, scan};
use crate::{
    chunk,
    profile::{Catalog, GrazerProfile},
};
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult,
    schema::{Activity, Animal, Plant},
};
use std::collections::{BTreeMap, BTreeSet};

/// Positive biomass indexed once per invocation. Changes from earlier bites are immediately
/// visible to subsequent animals in ID order, including exhaustion of a preferred target.
#[derive(Default)]
pub(super) struct Food {
    pub plants: BTreeMap<EntityId, (ComponentId, Plant)>,
    chunks: BTreeMap<Chunk, Vec<EntityId>>,
    changed: BTreeSet<EntityId>,
}
impl Food {
    pub fn read(host: &dyn Host, c: &Catalog, tick: u64) -> HostResult<Self> {
        let mut food = Self::default();
        scan(host, &c.plants, None, |component, id, bytes| {
            let p = Plant::decode(bytes)?;
            if p.biomass > 0
                && (p.next_update > tick || p.next_update == u64::MAX)
                && c.grass.contains_key(&p.species.0)
            {
                food.chunks.entry(chunk(p.position)).or_default().push(id);
                food.plants.insert(id, (component, p));
            }
            Ok(())
        })?;
        Ok(food)
    }
    pub fn candidates(&self, a: &Animal, profile: GrazerProfile, domain: Bounds) -> Vec<EntityId> {
        let current = match a.activity {
            Activity::Seeking(id)
                if self
                    .plants
                    .get(&id)
                    .is_some_and(|(_, p)| p.biomass > 0 && domain.contains(p.position)) =>
            {
                Some(id)
            }
            _ => None,
        };
        let at = a.position;
        let r = i32::from(profile.food_radius);
        let lo = chunk(Coord {
            x: at.x.saturating_sub(r),
            y: at.y.saturating_sub(r),
            z: at.z.saturating_sub(r),
        });
        let hi = chunk(Coord {
            x: at.x.saturating_add(r),
            y: at.y.saturating_add(r),
            z: at.z.saturating_add(r),
        });
        let mut nearby = vec![];
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                for z in lo.z..=hi.z {
                    for &id in self.chunks.get(&Chunk { x, y, z }).into_iter().flatten() {
                        let p = &self.plants[&id].1;
                        if p.biomass == 0 || Some(id) == current || !domain.contains(p.position) {
                            continue;
                        }
                        let d = i64::from(p.position.x - at.x).pow(2)
                            + i64::from(p.position.y - at.y).pow(2)
                            + i64::from(p.position.z - at.z).pow(2);
                        if d <= i64::from(r).pow(2) {
                            nearby.push((d, id));
                        }
                    }
                }
            }
        }
        nearby.sort_unstable();
        current
            .into_iter()
            .chain(nearby.into_iter().map(|(_, id)| id))
            .collect()
    }
    pub fn eat(&mut self, c: &Catalog, id: EntityId, requested: u16, tick: u64) -> u16 {
        let p = &mut self.plants.get_mut(&id).expect("selected food").1;
        let eaten = c.grass[&p.species.0].consume(p, requested, tick);
        if eaten > 0 {
            self.changed.insert(id);
        }
        eaten
    }
    pub fn submit(&self, host: &mut dyn Host) -> HostResult<()> {
        let edits = self
            .changed
            .iter()
            .map(|&id| {
                let (component, p) = &self.plants[&id];
                Edit::Update(*component, id, p.encode())
            })
            .collect::<Vec<_>>();
        Edit::submit(host, &edits)
    }
}
