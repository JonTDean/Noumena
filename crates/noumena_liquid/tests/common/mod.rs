//! A small hand-built world for liquid tests: 256 × 256 tiles and 32 levels, all ocean ring below sea
//! level 20 and open air above it, where basins are built from granite with `set_tile`.

#![allow(
    dead_code,
    reason = "each test target uses a different subset of these helpers"
)]

use bevy_math::IVec3;
use noumena_liquid::{ApplySummary, LiquidState, step, total_water};
use noumena_world::{
    ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
};

pub struct Sim {
    pub world_gen: WorldGen,
    pub registry: MaterialRegistry,
    pub store: ChunkStore,
    pub state: LiquidState,
}

pub fn config() -> WorldConfig {
    WorldConfig {
        width: 256,
        depth: 256,
        levels: 32,
        surface_level: 20,
        sea_level: 20,
    }
}

impl Sim {
    pub fn new() -> Sim {
        Sim::with(1, config())
    }

    /// A simulation of any world, for tests that need generated land.
    pub fn with(seed: u64, config: WorldConfig) -> Sim {
        let mut registry = MaterialRegistry::default();
        let world_gen = WorldGen::new(seed, config, &mut registry).unwrap();
        Sim {
            world_gen,
            registry,
            store: ChunkStore::default(),
            state: LiquidState::default(),
        }
    }

    fn material(&self, name: &str) -> noumena_world::MaterialIndex {
        self.registry
            .index_of(&format!("noumena.base:{name}"))
            .unwrap()
    }

    pub fn solid(&mut self, pos: IVec3) {
        let tile = Tile::new(self.material("granite"), Shape::Solid);
        self.store.set_tile(&self.world_gen, pos, tile);
    }

    pub fn open(&mut self, pos: IVec3) {
        let tile = Tile::new(self.material("air"), Shape::Open);
        self.store.set_tile(&self.world_gen, pos, tile);
    }

    pub fn water(&mut self, pos: IVec3, depth: u8) {
        let tile =
            Tile::new(self.material("air"), Shape::Open).with_liquid(LiquidKind::Water, depth);
        self.store.set_tile(&self.world_gen, pos, tile);
    }

    pub fn depth(&mut self, pos: IVec3) -> u8 {
        let tile = self.store.tile(&self.world_gen, pos);
        if tile.liquid_kind() == LiquidKind::Water {
            tile.liquid_depth()
        } else {
            0
        }
    }

    pub fn tick(&mut self) -> ApplySummary {
        step(&mut self.store, &self.world_gen, &mut self.state)
    }

    pub fn ticks(&mut self, n: u32) {
        for _ in 0..n {
            self.tick();
        }
    }

    /// An open-topped granite box: a floor one level below `min.z`, and walls one tile outside
    /// `min..=max` on x and y from `min.z` to `max.z`.
    pub fn basin(&mut self, min: IVec3, max: IVec3) {
        for y in min.y - 1..=max.y + 1 {
            for x in min.x - 1..=max.x + 1 {
                self.solid(IVec3::new(x, y, min.z - 1));
                let wall = x < min.x || x > max.x || y < min.y || y > max.y;
                for z in min.z..=max.z {
                    if wall {
                        self.solid(IVec3::new(x, y, z));
                    }
                }
            }
        }
    }

    /// Total water in the chunks covering `min..=max`.
    pub fn total(&mut self, min: IVec3, max: IVec3) -> u64 {
        let (a, b) = (ChunkCoord::of(min).0, ChunkCoord::of(max).0);
        let mut region = Vec::new();
        for z in a.z..=b.z {
            for y in a.y..=b.y {
                for x in a.x..=b.x {
                    region.push(ChunkCoord(IVec3::new(x, y, z)));
                }
            }
        }
        total_water(&mut self.store, &self.world_gen, &region)
    }
}

pub fn v(x: i32, y: i32, z: i32) -> IVec3 {
    IVec3::new(x, y, z)
}

/// Water in the tiles of `min..=max`.
pub fn sum(sim: &mut Sim, min: IVec3, max: IVec3) -> u64 {
    let mut total = 0;
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                total += u64::from(sim.depth(v(x, y, z)));
            }
        }
    }
    total
}
