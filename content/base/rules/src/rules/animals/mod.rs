mod domain;
mod food;
mod routes;
use super::{
    Catalog,
    records::{Edit, scan},
};
use crate::{chunk, profile::GrazerProfile};
use domain::domain;
use noumena_mod_sdk::{
    Bounds, Chunk, ComponentId, Coord, EdgeMask, EntityId, Host, HostResult,
    schema::{Activity, Animal},
};
use routes::{Route, Routes};
use std::collections::BTreeMap;

pub(super) use domain::plan;

struct Due {
    component: ComponentId,
    a: Animal,
    profile: GrazerProfile,
    bounds: Bounds,
    active: bool,
    edges: EdgeMask,
    candidates: Vec<EntityId>,
    full_radius: bool,
}
impl Due {
    fn extend_food(&mut self, food: &food::Food) -> bool {
        if self.full_radius {
            return false;
        }
        self.candidates = food.candidates(&self.a, self.profile.food_radius, self.bounds);
        self.full_radius = true;
        true
    }
    fn route(&self, goal: Coord) -> Route {
        Route::new(
            self.bounds,
            self.a.position,
            goal,
            self.profile.path_node_budget,
        )
    }
}

pub(super) fn run(host: &mut dyn Host, c: &Catalog) -> HostResult<()> {
    let world = host.world()?;
    let Some(habitat) = world.habitat else {
        return Ok(());
    };
    let ctx = host.context()?;
    let mut due = BTreeMap::new();
    scan(
        host,
        &c.grazer_components,
        Some(ctx.tick),
        |component, id, bytes| {
            let mut a = Animal::decode(bytes)?;
            if let Some(&profile) = c.grazers.get(&a.species.0) {
                profile.account(&mut a, ctx.tick);
                let active = !profile.dead(&a) && !profile.resting(&mut a);
                let bounds = domain(a.position, profile.food_radius, habitat);
                due.insert(
                    id,
                    Due {
                        component,
                        a,
                        profile,
                        bounds,
                        active,
                        edges: EdgeMask::default(),
                        candidates: vec![],
                        full_radius: false,
                    },
                );
            }
            Ok(())
        },
    )?;
    if due.is_empty() {
        return Ok(());
    }
    let mut population = BTreeMap::<Chunk, usize>::new();
    scan(host, &c.animals, None, |_, _, bytes| {
        *population
            .entry(chunk(Animal::decode(bytes)?.position))
            .or_default() += 1;
        Ok(())
    })?;
    let metadata = host.world_metadata()?;
    let cap = usize::from(metadata.animals_per_chunk);
    let mut last = metadata.last_entity;
    let mut food = if due
        .values()
        .any(|d| d.active && d.a.hunger >= d.profile.forage_hunger)
    {
        food::Food::read(host, c, ctx.tick)?
    } else {
        food::Food::default()
    };
    let starts = due
        .values()
        .filter(|d| d.active)
        .map(|d| (d.bounds, d.a.position))
        .collect::<Vec<_>>();
    let mut masks = routes::edges(host, &starts)?.into_iter();
    for d in due.values_mut().filter(|d| d.active) {
        d.edges = masks.next().expect("one mask per active grazer");
        if d.a.hunger >= d.profile.forage_hunger {
            let radius = d.profile.food_radius.min(2);
            d.candidates = food.candidates(&d.a, radius, d.bounds);
            d.full_radius = radius == d.profile.food_radius;
            if d.candidates.is_empty() {
                d.extend_food(&food);
            }
        }
    }
    let mut routes = Routes::for_food(host, &mut due, &food)?;
    let mut edits = Vec::new();
    for (id, mut d) in due {
        let mut a = d.a;
        let from = chunk(a.position);
        if d.profile.dead(&a) {
            *population.get_mut(&from).expect("inhabited chunk") -= 1;
            edits.push(Edit::Kill(id));
            continue;
        }
        let mut eaten = 0;
        if d.active {
            let mask = d.edges;
            let fits = |to: Coord| {
                let dest = chunk(to);
                dest == from || population.get(&dest).copied().unwrap_or(0) < cap
            };
            let mut index = 0;
            let target = loop {
                let Some(&candidate) = d.candidates.get(index) else {
                    if d.a.hunger >= d.profile.forage_hunger && d.extend_food(&food) {
                        continue;
                    }
                    break None;
                };
                index += 1;
                let p = &food.plants[&candidate].1;
                if p.biomass > 0
                    && let Some(next) = routes.step(host, d.route(p.position))?
                    && fits(next)
                {
                    break Some((candidate, p.position, next));
                }
            };
            if let Some((id, goal, next)) = target {
                a.position = next;
                a.activity = Activity::Seeking(id);
                if next == goal {
                    eaten = food.eat(c, id, d.profile.bite(&a), ctx.tick);
                    d.profile.feed(&mut a, eaten);
                    a.activity = Activity::Wandering;
                }
            } else {
                a.activity = Activity::Wandering;
                a.position = routes::wander(
                    a.position,
                    mask,
                    crate::wander(ctx.seed, id, a.position, ctx.tick),
                    fits,
                );
            }
        }
        let dest = chunk(a.position);
        if from != dest {
            *population.get_mut(&from).expect("inhabited chunk") -= 1;
            *population.entry(dest).or_default() += 1;
        }
        let active = world
            .active
            .is_some_and(|bounds| bounds.contains(a.position));
        a.next_update = d.profile.deadline(ctx.tick, active);
        if d.profile.can_breed(&a, eaten, ctx.tick) && population[&dest] < cap && last < u64::MAX {
            last += 1;
            *population.get_mut(&dest).expect("parent population") += 1;
            edits.push(Edit::Spawn(
                d.component,
                d.profile.breed(&mut a, ctx.tick).encode()?,
            ));
        }
        edits.push(Edit::Update(d.component, id, a.encode()?));
    }
    food.submit(host)?;
    Edit::submit(host, &edits)
}
