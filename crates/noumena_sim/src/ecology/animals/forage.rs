use bevy_math::IVec3;
use noumena_navigation::NavigationMap;
use noumena_world::ChunkCoord;

use super::{Animal, AnimalActivity, EcologyConfig, EcologyState, FOOD_RADIUS, LifeId};
use crate::ecology::seed::rank;

const QUERY_BUDGET: usize = 2048;

impl EcologyState {
    fn fits_step(&self, from: IVec3, to: IVec3, config: &EcologyConfig) -> bool {
        let c = ChunkCoord::of(to);
        c == ChunkCoord::of(from)
            || self.herd.density.get(&c).copied().unwrap_or(0)
                < usize::from(config.animals_per_chunk)
    }

    fn step_toward(
        &self,
        map: &mut NavigationMap,
        a: &Animal,
        id: LifeId,
        config: &EcologyConfig,
    ) -> Option<IVec3> {
        let p = self.plants.get(&id)?;
        if p.biomass == 0 || !map.bounds().contains(p.position) {
            return None;
        }
        let path = map
            .find_path_with_budget(a.position, p.position, QUERY_BUDGET)
            .ok()?;
        let step = path.get(1).copied().unwrap_or(a.position);
        self.fits_step(a.position, step, config).then_some(step)
    }

    fn food_step(
        &self,
        map: &mut NavigationMap,
        a: &Animal,
        config: &EcologyConfig,
    ) -> Option<(LifeId, IVec3)> {
        let current = match a.activity {
            AnimalActivity::Seeking(id) => Some(id),
            _ => None,
        };
        if let Some(id) = current
            && let Some(step) = self.step_toward(map, a, id, config)
        {
            return Some((id, step));
        }
        // The zero-distance candidate is often available after a previous meal.
        let local = self
            .occupied
            .get(&ChunkCoord::of(a.position))
            .and_then(|tiles| tiles.get(&ChunkCoord::local_index(a.position)))
            .copied();
        if let Some(id) = local
            && self.plants[&id].biomass > 0
            && map.is_walkable(a.position)
        {
            return Some((id, a.position));
        }
        let mut ids = self.nearby_edible(a.position, u32::from(FOOD_RADIUS));
        ids.sort_unstable_by_key(|id| (self.plants[id].position.distance_squared(a.position), *id));
        ids.into_iter()
            .filter(|id| Some(*id) != current)
            .find_map(|id| self.step_toward(map, a, id, config).map(|step| (id, step)))
    }

    fn wander(
        &self,
        map: &NavigationMap,
        a: &Animal,
        config: &EcologyConfig,
        random: u64,
    ) -> IVec3 {
        let directions = [IVec3::X, IVec3::Y, IVec3::NEG_X, IVec3::NEG_Y, IVec3::ZERO];
        for offset in 0..directions.len() {
            let axis = directions[((random % 5) as usize + offset) % 5];
            for dz in [0, 1, -1, -2, -3, -4] {
                let to = a.position + axis + IVec3::Z * dz;
                if to != a.position
                    && map.can_step(a.position, to)
                    && self.fits_step(a.position, to, config)
                {
                    return to;
                }
            }
        }
        a.position
    }

    pub(super) fn forage(
        &mut self,
        map: &mut NavigationMap,
        a: &mut Animal,
        id: LifeId,
        config: &EcologyConfig,
        seed: u64,
        t: u64,
    ) -> u16 {
        let from = a.position;
        let mut eaten = 0;
        if a.hunger >= super::FORAGE_HUNGER
            && let Some((target, step)) = self.food_step(map, a, config)
        {
            a.activity = AnimalActivity::Seeking(target);
            a.position = step;
            if self.plants[&target].position == step {
                eaten = self.consume(target, a.hunger.div_ceil(32).min(16) as u16, t, config);
                a.hunger = a.hunger.saturating_sub(u32::from(eaten) * 32);
                a.activity = AnimalActivity::Wandering;
            }
        } else {
            a.activity = AnimalActivity::Wandering;
            let random = rank(b"grazer-wander", seed ^ id, from) ^ t.rotate_left(17);
            a.position = self.wander(map, a, config, random);
        }
        if from != a.position {
            let new = ChunkCoord::of(a.position);
            if ChunkCoord::of(from) != new {
                self.herd.leave(ChunkCoord::of(from));
                *self.herd.density.entry(new).or_default() += 1;
            }
            self.herd.index.move_to(id, a.position);
        }
        eaten
    }
}
