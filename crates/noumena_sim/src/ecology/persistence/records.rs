use super::*;
use crate::ecology::{Animal, AnimalActivity, Plant, state::deadline};

pub(super) fn position(
    state: &EcologyState,
    id: u64,
    pos: [i32; 3],
    world: &WorldConfig,
) -> Result<IVec3, &'static str> {
    if id == 0
        || id > state.last_id()
        || state.plants().contains_key(&id)
        || state.animals().contains_key(&id)
    {
        return Err("duplicate or unissued ecology ID");
    }
    let p = IVec3::from_array(pos);
    if !(0..world.levels as i32).contains(&p.z)
        || !state.habitat().is_some_and(|b| b.contains(p.truncate()))
    {
        return Err("inhabitant outside world's habitat");
    }
    Ok(p)
}

fn timely(last: u64, next: u64, tick: u64) -> bool {
    last <= tick && next >= tick.saturating_add(1)
}

pub(super) fn plant(
    state: &mut EcologyState,
    p: disk::Plant,
    c: &EcologyConfig,
    g: &WorldGen,
    tick: u64,
) -> Result<(), &'static str> {
    let pos = position(state, p.id, p.position, &g.config)?;
    // Grazing accounts age between mortality batches. A surviving plant may cross its
    // lifespan, but cannot accrue more than one outstanding plant interval beyond it.
    let oldest = (c.lifespan.get() - 1).saturating_add(u32::from(c.plant_interval.get()));
    if p.age_ticks > oldest
        || p.species != 0
        || p.biomass > c.mature_biomass.get()
        || p.growth_remainder >= c.growth_ticks.get()
        || (p.biomass == c.mature_biomass.get() && p.growth_remainder != 0)
        || !timely(p.last_accounted, p.next_update, tick)
        || p.next_update != deadline(pos, g.seed, c, p.last_accounted)
    {
        return Err("invalid plant species, biomass, growth or deadline");
    }
    let sites = state.occupied.get(&ChunkCoord::of(pos));
    if sites.map_or(0, |sites| sites.len()) >= usize::from(c.plants_per_chunk)
        || sites.is_some_and(|sites| sites.contains_key(&ChunkCoord::local_index(pos)))
    {
        return Err("plant occupancy or capacity exceeded");
    }
    state.insert_plant(
        p.id,
        Plant {
            // Format 2 knows only the base species, as legacy zero.
            species: state.base.grass,
            position: pos,
            biomass: p.biomass,
            growth_remainder: p.growth_remainder,
            age_ticks: p.age_ticks,
            last_accounted: p.last_accounted,
            next_update: p.next_update,
        },
    );
    Ok(())
}

pub(super) fn animal(
    state: &mut EcologyState,
    a: disk::Animal,
    c: &EcologyConfig,
    generator: &WorldGen,
    tick: u64,
) -> Result<(), &'static str> {
    let pos = position(state, a.id, a.position, &generator.config)?;
    let resting = matches!(a.activity, disk::Activity::Resting);
    if (resting && a.fatigue == 0)
        || (!resting && a.fatigue >= 384)
        || (matches!(a.activity, disk::Activity::Seeking(_))
            && a.hunger < crate::ecology::animals::FORAGE_HUNGER)
        || a.species != 0
        || a.age_ticks >= 4608
        || a.hunger >= 1536
        || a.fatigue >= 384 + 64
        || !timely(a.last_accounted, a.next_update, tick)
        || a.reproduce_after > a.last_accounted.saturating_add(1023)
    {
        return Err("invalid grazer species, needs or deadline");
    }
    if state
        .herd
        .density
        .get(&ChunkCoord::of(pos))
        .copied()
        .unwrap_or(0)
        >= usize::from(c.animals_per_chunk)
    {
        return Err("animal chunk capacity exceeded");
    }
    let animal = Animal {
        species: state.base.grazer,
        position: pos,
        age_ticks: a.age_ticks,
        hunger: a.hunger,
        fatigue: a.fatigue,
        reproduce_after: a.reproduce_after,
        last_accounted: a.last_accounted,
        next_update: a.next_update,
        activity: match a.activity {
            disk::Activity::Wandering => AnimalActivity::Wandering,
            disk::Activity::Seeking(id) => AnimalActivity::Seeking(id),
            disk::Activity::Resting => AnimalActivity::Resting,
        },
    };
    // The current tier may have changed since the decision. Only an untouched founder
    // can have an initial phase different from both tier deadlines.
    let t = animal.last_accounted;
    if animal.next_update != Animal::tier_deadline(t, true)
        && animal.next_update != Animal::tier_deadline(t, false)
        && !legacy_founder(&animal, generator.seed, pos, t)
    {
        return Err("impossible grazer decision deadline");
    }
    state.add_animal(a.id, animal);
    Ok(())
}

fn legacy_founder(animal: &Animal, seed: u64, pos: IVec3, t: u64) -> bool {
    let phase = crate::ecology::seed::rank(b"grazer-founder", seed, pos);
    animal.hunger == 128
        && animal.fatigue == 0
        && animal.age_ticks == (phase % 2048) as u32
        && animal.reproduce_after == t.saturating_add(512 + phase % 512)
        && animal.activity == AnimalActivity::Wandering
        && animal.next_update == t.saturating_add(1 + phase % 64)
}
