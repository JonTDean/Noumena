mod sites;
mod tiles;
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
use tiles::Tiles;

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
    mut visit: impl FnMut(ComponentId, EntityId, Plant, crate::profile::GrassProfile),
) -> HostResult<()> {
    scan(
        host,
        &c.grass_components,
        Some(t),
        |component, id, bytes| {
            let mut p = Plant::decode(bytes)?;
            if let Some(&profile) = c.grass.get(&p.species.0) {
                profile.account(&mut p, t);
                visit(component, id, p, profile);
            }
            Ok(())
        },
    )
}
pub(super) fn plan(host: &dyn PlanHost, c: &Catalog) -> HostResult<Vec<Chunk>> {
    let Some(bounds) = host.world()?.habitat else {
        return Ok(vec![]);
    };
    let t = host.context()?.tick;
    let mut chunks = BTreeSet::new();
    due(host, c, t, |_, _, p, profile| {
        let home = chunk(p.position);
        chunks.insert(home);
        if p.age_ticks < profile.lifespan.get() && p.biomass == profile.mature_biomass.get() {
            for site in candidates(p.position, bounds, 0) {
                let neighbor = chunk(site);
                if neighbor != home {
                    chunks.insert(neighbor);
                }
            }
        }
    })?;
    Ok(chunks.into_iter().collect())
}

fn terrain(host: &dyn Host, positions: Tiles) -> HostResult<Tiles> {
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
    let positions = positions.positions();
    let mut result = Tiles::default();
    for page in positions.chunks(MAX_RECORDS) {
        for (&at, bits) in page.iter().zip(host.terrain(page)?) {
            let dry = bits & (0x1f << 16) == 0;
            let shape = (bits >> 12) & 15;
            if dry && matches!(shape, 1 | 3..=9) && materials.contains(&(bits & 0xfff)) {
                result.insert(at);
            }
        }
    }
    Ok(result)
}

pub(super) fn run(host: &mut dyn Host, c: &Catalog) -> HostResult<()> {
    let Some(bounds) = host.world()?.habitat else {
        return Ok(());
    };
    let ctx = host.context()?;
    let mut records = Vec::new();
    let mut positions = Tiles::default();
    let mut chunks = BTreeSet::new();
    let mut deadlines = BTreeMap::new();
    let mut deadline = |p: Coord, profile: crate::profile::GrassProfile| {
        *deadlines
            .entry((chunk(p), profile.plant_interval))
            .or_insert_with(|| profile.deadline(p, ctx.seed, ctx.tick))
    };
    due(host, c, ctx.tick, |component, id, mut p, profile| {
        positions.insert(p.position);
        if p.age_ticks < profile.lifespan.get() && p.biomass == profile.mature_biomass.get() {
            for site in candidates(p.position, bounds, 0) {
                positions.insert(site);
                chunks.insert(chunk(site));
            }
        }
        p.next_update = deadline(p.position, profile);
        records.push((id, component, p));
    })?;
    if records.is_empty() {
        return Ok(());
    }
    if c.grass_components.len() > 1 {
        records.sort_unstable_by_key(|r| r.0);
    }
    let soil = terrain(host, positions)?;
    let mut edits = Vec::new();
    let mut dead = BTreeSet::new();
    records.retain(|(id, _, p)| {
        let alive = p.age_ticks < c.grass[&p.species.0].lifespan.get() && soil.contains(p.position);
        if !alive {
            dead.insert(*id);
            edits.push(Edit::Kill(*id));
        }
        alive
    });
    let mut sites = sites::Sites::read(host, &c.plants, &chunks, &dead)?;
    let metadata = host.world_metadata()?;
    let mut last = metadata.last_entity;
    for (id, component, mut p) in records {
        let profile = c.grass[&p.species.0];
        if p.biomass == profile.mature_biomass.get() && last < u64::MAX {
            let rotation =
                ((id.get() ^ ctx.seed ^ (ctx.tick / u64::from(profile.plant_interval.get()))) & 3)
                    as usize;
            let birth = candidates(p.position, bounds, rotation)
                .find(|&at| soil.contains(at) && sites.claim(at, metadata.plants_per_chunk));
            if let Some(at) = birth {
                last += 1;
                p.biomass -= profile.mature_biomass.get().div_ceil(2);
                let next = deadline(at, profile);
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
