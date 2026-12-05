mod sites;
use super::{
    Catalog,
    records::{Edit, scan},
};
use crate::chunk;
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EntityId, Host, HostResult, PlanHost,
    abi::MAX_RECORDS,
    schema::{DefinitionKey, DefinitionKind, Plant},
};
use std::collections::{BTreeMap, BTreeSet};

fn candidates(p: Coord, bounds: Bounds, start: usize) -> impl Iterator<Item = Coord> {
    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    (0..4)
        .map(move |offset| {
            let (dx, dy) = directions[(start + offset) % 4];
            Coord {
                x: p.x + dx,
                y: p.y + dy,
                ..p
            }
        })
        .filter(move |&p| bounds.contains(p))
}

fn due(
    host: &dyn PlanHost,
    c: &Catalog,
    t: u64,
) -> HostResult<BTreeMap<EntityId, (ComponentId, Plant)>> {
    let mut due = BTreeMap::new();
    scan(host, &c.plants, Some(t), |component, id, bytes| {
        let p = Plant::decode(bytes)?;
        if c.grass.contains_key(&p.species.0) {
            due.insert(id, (component, p));
        }
        Ok(())
    })?;
    Ok(due)
}

pub(super) fn plan(host: &dyn PlanHost, c: &Catalog) -> HostResult<Vec<Chunk>> {
    let Some(bounds) = host.world()?.habitat else {
        return Ok(vec![]);
    };
    let t = host.context()?.tick;
    let mut chunks = BTreeSet::new();
    for (_, mut p) in due(host, c, t)?.into_values() {
        let profile = c.grass[&p.species.0];
        profile.account(&mut p, t);
        chunks.insert(chunk(p.position));
        if p.age_ticks < profile.lifespan.get() && p.biomass == profile.mature_biomass.get() {
            chunks.extend(candidates(p.position, bounds, 0).map(chunk));
        }
    }
    Ok(chunks.into_iter().collect())
}

fn terrain(host: &dyn Host, positions: BTreeSet<Coord>) -> HostResult<BTreeMap<Coord, bool>> {
    let names =
        ["noumena.base:soil", "noumena.base:grass"].map(|s| DefinitionKey::Name(s.to_owned()));
    let materials = host
        .definitions(&names)?
        .into_iter()
        .flatten()
        .filter_map(|d| match d.kind {
            DefinitionKind::Material { packed_index } => Some(u32::from(packed_index)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let positions = positions.into_iter().collect::<Vec<_>>();
    let mut result = BTreeMap::new();
    for page in positions.chunks(MAX_RECORDS) {
        for (&at, bits) in page.iter().zip(host.terrain(page)?) {
            let dry = bits & (0x1f << 16) == 0;
            let shape = (bits >> 12) & 15;
            result.insert(
                at,
                dry && matches!(shape, 1 | 3..=9) && materials.contains(&(bits & 0xfff)),
            );
        }
    }
    Ok(result)
}

pub(super) fn run(host: &mut dyn Host, c: &Catalog) -> HostResult<()> {
    let Some(bounds) = host.world()?.habitat else {
        return Ok(());
    };
    let ctx = host.context()?;
    let mut due = due(host, c, ctx.tick)?;
    if due.is_empty() {
        return Ok(());
    }
    let mut positions = BTreeSet::new();
    let mut chunks = BTreeSet::new();
    for (_, p) in due.values_mut() {
        let profile = c.grass[&p.species.0];
        profile.account(p, ctx.tick);
        positions.insert(p.position);
        if p.age_ticks < profile.lifespan.get() && p.biomass == profile.mature_biomass.get() {
            for site in candidates(p.position, bounds, 0) {
                positions.insert(site);
                chunks.insert(chunk(site));
            }
        }
        p.next_update = profile.deadline(p.position, ctx.seed, ctx.tick);
    }
    let soil = terrain(host, positions)?;
    let mut edits = Vec::new();
    let mut dead = BTreeSet::new();
    due.retain(|id, (_, p)| {
        let alive = p.age_ticks < c.grass[&p.species.0].lifespan.get() && soil[&p.position];
        if !alive {
            dead.insert(*id);
            edits.push(Edit::Kill(*id));
        }
        alive
    });
    let mut sites = sites::Sites::read(host, &c.plants, &chunks, &dead)?;
    let metadata = host.world_metadata()?;
    let mut last = metadata.last_entity;
    for (id, (component, mut p)) in due {
        let profile = c.grass[&p.species.0];
        if p.biomass == profile.mature_biomass.get() && last < u64::MAX {
            let rotation =
                ((id.get() ^ ctx.seed ^ (ctx.tick / u64::from(profile.plant_interval.get()))) & 3)
                    as usize;
            let birth = candidates(p.position, bounds, rotation)
                .find(|&at| soil[&at] && sites.claim(at, metadata.plants_per_chunk));
            if let Some(at) = birth {
                last += 1;
                p.biomass -= profile.mature_biomass.get().div_ceil(2);
                let next = profile.deadline(at, ctx.seed, ctx.tick);
                edits.push(Edit::Spawn(
                    component,
                    profile.offspring(p.species, at, ctx.tick, next).encode(),
                ));
            }
        }
        edits.push(Edit::Update(component, id, p.encode()));
    }
    Edit::submit(host, &edits)
}
