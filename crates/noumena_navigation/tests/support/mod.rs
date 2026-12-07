use bevy_math::IVec3;
use noumena_navigation::{NavigationBounds, NavigationMap};
use noumena_world::{
    Chunk, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
};

pub fn tile(shape: Shape) -> Tile {
    Tile::new(MaterialIndex(0), shape)
}

pub struct Terrain {
    pub generator: WorldGen,
    pub store: ChunkStore,
    pub bounds: NavigationBounds,
}

impl Terrain {
    pub fn new(min: IVec3, max: IVec3) -> Self {
        let config = WorldConfig {
            width: 128,
            depth: 128,
            ..WorldConfig::default()
        };
        let generator = WorldGen::new(7, config, &mut MaterialRegistry::default()).unwrap();
        let bounds = NavigationBounds::clipped(&generator, min, max).unwrap();
        let mut store = ChunkStore::default();
        for coord in bounds.required_chunks() {
            store.insert_loaded(coord, Chunk::Uniform(tile(Shape::Solid)));
        }
        Self {
            generator,
            store,
            bounds,
        }
    }
    pub fn set(&mut self, pos: IVec3, shape: Shape) {
        self.store.set_tile(&self.generator, pos, tile(shape));
    }
    pub fn map(&mut self) -> NavigationMap {
        NavigationMap::build(&self.generator, &mut self.store, self.bounds).unwrap()
    }
}
