use super::*;
use std::sync::LazyLock;

/// Visit the four nearest squared-distance shells before enumerating the full eight-tile sphere.
/// A shell can contain several edible plants. Stable ID resolves its distance ties.
static SHELLS: LazyLock<[Vec<IVec3>; 4]> = LazyLock::new(|| {
    let mut shells = std::array::from_fn(|_| Vec::new());
    for z in -2..=2 {
        for y in -2..=2 {
            for x in -2..=2 {
                let offset = IVec3::new(x, y, z);
                let d = offset.length_squared();
                if (1..=4).contains(&d) {
                    shells[(d - 1) as usize].push(offset);
                }
            }
        }
    }
    shells
});

impl EcologyState {
    pub(super) fn plant_at(&self, p: IVec3) -> Option<LifeId> {
        self.occupied
            .get(&ChunkCoord::of(p))?
            .get(&ChunkCoord::local_index(p))
            .copied()
    }

    pub(super) fn nearest_food(
        &self,
        map: &mut NavigationMap,
        a: &Animal,
        config: &EcologyConfig,
        current: Option<LifeId>,
    ) -> Option<(LifeId, IVec3)> {
        let mut try_id = |id| self.step_toward(map, a, id, config).map(|step| (id, step));
        // The largest shell contains twelve offsets. No allocation in the frequent short search.
        let mut ids = [0; 12];
        for shell in SHELLS.iter() {
            let mut n = 0;
            for &offset in shell {
                if let Some(id) = self.plant_at(a.position + offset)
                    && Some(id) != current
                {
                    ids[n] = id;
                    n += 1;
                }
            }
            ids[..n].sort_unstable();
            if let Some(found) = ids[..n].iter().copied().find_map(&mut try_id) {
                return Some(found);
            }
        }
        let mut ranked: Vec<_> = self
            .nearby_edible(a.position, u32::from(FOOD_RADIUS))
            .into_iter()
            .filter(|id| Some(*id) != current)
            .map(|id| (self.plants[&id].position.distance_squared(a.position), id))
            .filter(|(d, _)| *d > 4)
            .collect();
        ranked.sort_unstable();
        ranked.into_iter().find_map(|(_, id)| try_id(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecology::{BaseSpecies, Plant};
    use noumena_navigation::NavigationBounds;
    use noumena_world::{
        Chunk, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
    };
    #[test]
    fn nearest_reachable_food_keeps_id_ties_and_skips_an_unreachable_level() {
        let generator =
            WorldGen::new(0, WorldConfig::default(), &mut MaterialRegistry::default()).unwrap();
        let p = IVec3::new(31, 15, 16);
        let bounds =
            NavigationBounds::clipped(&generator, p - IVec3::splat(8), p + IVec3::splat(8))
                .unwrap();
        let mut store = ChunkStore::default();
        for c in bounds.required_chunks() {
            store.insert_loaded(c, Chunk::Uniform(Tile::new(MaterialIndex(0), Shape::Floor)));
        }
        let mut map = NavigationMap::build(&generator, &mut store, bounds).unwrap();
        let mut state = EcologyState::default();
        for offset in [IVec3::Z, IVec3::X, IVec3::NEG_X, IVec3::X * 5] {
            state
                .add_plant(Plant {
                    species: BaseSpecies::default().grass,
                    position: p + offset,
                    biomass: 8,
                    age_ticks: 0,
                    growth_remainder: 0,
                    last_accounted: 0,
                    next_update: 64,
                })
                .unwrap();
        }
        let a = Animal::founder(0, p, 0, BaseSpecies::default().grazer);
        let cfg = EcologyConfig::default();
        assert_eq!(state.food_step(&mut map, &a, &cfg), Some((2, p + IVec3::X)));
        state.consume(2, 8, 0, &cfg);
        assert_eq!(state.food_step(&mut map, &a, &cfg), Some((3, p - IVec3::X)));
        state.consume(3, 8, 0, &cfg);
        assert_eq!(state.food_step(&mut map, &a, &cfg), Some((4, p + IVec3::X)));
    }
}
