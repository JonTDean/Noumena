//! The cache keeps current committed maps, passing over those an open ledger holds, and keeps a
//! map's latest searches with it, within the caps on each.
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

fn search(domain: Domain, i: i32) -> Search {
    (domain, [i, 0, 0], [0, 0, 0])
}

/// A complete search whose route holds `positions` positions.
fn found(positions: usize) -> Searched {
    (Ok(vec![IVec3::ZERO; positions]), 1)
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
    cache.remember(search(b, 0), found(2));
    assert_eq!(cache.kept(), (2, 1));
    // c gives up b, the oldest map not held, and its search.
    let also_held = terrain.map(c);
    cache.keep(c, &also_held);
    assert_eq!(cache.kept(), (2, 0));
    assert!(cache.map(&b, &terrain.store).is_none());
    let kept = cache.map(&a, &terrain.store).expect("a is kept");
    assert!(Arc::ptr_eq(&kept, &held), "the very map, not a copy");
    drop(kept);
    // Every map kept is held: d is not kept.
    cache.keep(d, &terrain.map(d));
    assert_eq!(cache.kept(), (2, 0));
    assert!(cache.map(&d, &terrain.store).is_none());
    // A map whose terrain has changed is given up as it is asked for, with its searches.
    cache.remember(search(a, 0), found(2));
    terrain.flip(IVec3::new(1, 1, 1));
    assert!(cache.map(&a, &terrain.store).is_none());
    assert_eq!(cache.kept(), (1, 0));
    assert!(cache.map(&c, &terrain.store).is_some());
}

#[test]
fn a_maps_searches_are_its_latest_64_and_all_maps_the_latest_within_the_caps() {
    let mut terrain = Terrain::new();
    let [a, b, c, _] = domains();
    let mut cache = PathCache {
        searches: Fifo::new(70, usize::MAX),
        ..PathCache::default()
    };
    cache.keep(a, &terrain.map(a));
    cache.keep(b, &terrain.map(b));
    for i in 0..65 {
        cache.remember(search(a, i), found(2));
    }
    let kept = |cache: &PathCache, domain, i| cache.searches.get(&search(domain, i)).is_some();
    assert!(!kept(&cache, a, 0) && kept(&cache, a, 1) && kept(&cache, a, 64));
    // A search remembered again, a route past 4,096 positions or a search on a map not kept is
    // not remembered.
    cache.remember(search(a, 64), (Err(PathError::NoRoute), 9));
    cache.remember(search(b, 0), found(4097));
    cache.remember(search(c, 0), found(2));
    assert_eq!(cache.kept(), (2, 64));
    assert_eq!(cache.searched(&search(a, 64)), Some(found(2)));
    // Eight more on b pass the 70 kept in all: a's two oldest are forgotten.
    for i in 0..8 {
        cache.remember(search(b, i), found(4096));
    }
    assert_eq!(cache.kept(), (2, 70));
    assert!(!kept(&cache, a, 2) && kept(&cache, a, 3) && kept(&cache, b, 0));
    // Giving a's map up forgets the rest of its searches, and b's are kept.
    cache.keep(a, &terrain.map(a));
    assert_eq!(cache.kept(), (2, 8));
    // A route is held as its positions and 256 bytes, 49,408 bytes for the longest: two fill
    // twice that, and a byte less holds one.
    for (less, held) in [(0, 2), (1, 1)] {
        let mut cache = PathCache {
            searches: Fifo::new(16, 2 * (256 + 4096 * 12) - less),
            ..PathCache::default()
        };
        cache.keep(a, &terrain.map(a));
        for i in 0..3 {
            cache.remember(search(a, i), found(4096));
        }
        assert_eq!(cache.kept(), (1, held));
        let latest = [0, 1, 2].map(|i| kept(&cache, a, i));
        assert_eq!(latest, [false, held == 2, true]);
    }
}
