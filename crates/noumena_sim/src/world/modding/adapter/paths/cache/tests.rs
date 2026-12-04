//! The cache keeps current committed maps, passing over those an open ledger holds.
use super::*;
use bevy_math::IVec3;
use noumena_navigation::NavigationBounds;
use noumena_world::{MaterialRegistry, Shape, Tile, WorldConfig, WorldGen};

struct Terrain {
    generator: WorldGen,
    store: ChunkStore,
}

impl Terrain {
    fn new() -> Self {
        let config = WorldConfig {
            width: 128,
            depth: 128,
            ..WorldConfig::default()
        };
        let generator = WorldGen::new(7, config, &mut MaterialRegistry::default()).unwrap();
        let store = ChunkStore::default();
        Self { generator, store }
    }

    /// The committed map of `domain`.
    fn map(&mut self, domain: Domain) -> Arc<NavigationMap> {
        let [lo, hi] = domain.map(IVec3::from_array);
        let bounds = NavigationBounds::clipped(&self.generator, lo, hi - IVec3::ONE).unwrap();
        Arc::new(NavigationMap::build(&self.generator, &mut self.store, bounds).unwrap())
    }

    /// Turns the tile at `position` solid, or else open, changing its walkability.
    fn flip(&mut self, position: IVec3) {
        let tile = self.store.tile(&self.generator, position);
        let shape = match tile.shape() {
            Shape::Solid => Shape::Open,
            _ => Shape::Solid,
        };
        let flipped = Tile::new(tile.material(), shape);
        self.store.set_tile(&self.generator, position, flipped);
    }
}

/// Four domains of 4 x 4 x 4 tiles, each in a chunk of its own.
fn domains() -> [Domain; 4] {
    [0, 1, 2, 3].map(|i| [[32 * i, 0, 0], [32 * i + 4, 4, 4]])
}

#[test]
fn kept_maps_are_current_ones_and_those_a_ledger_holds_are_passed_over() {
    let mut terrain = Terrain::new();
    let [a, b, c, d] = domains();
    let mut cache = PathCache {
        maps: Fifo::new(2, usize::MAX),
        ..PathCache::default()
    };
    // An open ledger holds a's map.
    let held = terrain.map(a);
    cache.keep(a, &held);
    cache.keep(b, &terrain.map(b));
    assert_eq!(cache.kept(), 2);
    // c gives up b, the oldest map not held.
    let also_held = terrain.map(c);
    cache.keep(c, &also_held);
    assert_eq!(cache.kept(), 2);
    assert!(cache.map(&b, &terrain.store).is_none());
    let kept = cache.map(&a, &terrain.store).expect("a is kept");
    assert!(Arc::ptr_eq(&kept, &held), "the very map, not a copy");
    drop(kept);
    // Every map kept is held: d is not kept.
    cache.keep(d, &terrain.map(d));
    assert_eq!(cache.kept(), 2);
    assert!(cache.map(&d, &terrain.store).is_none());
    // A map whose terrain has changed is given up as it is asked for.
    terrain.flip(IVec3::new(1, 1, 1));
    assert!(cache.map(&a, &terrain.store).is_none());
    assert_eq!(cache.kept(), 1);
    assert!(cache.map(&c, &terrain.store).is_some());
}
