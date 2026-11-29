//! Liquids at the boundaries of the simulation: the world edge and the sea, chunks generated
//! mid-flood, sleeping chunks, and chunks nobody is looking at.

mod common;

use bevy_app::App;
use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use common::{Sim, sum, v};
use noumena_liquid::LiquidPlugin;
use noumena_sim::{SimPlugin, TickPacing, ViewChunks, WorldPlugin};
use noumena_world::{
    ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Tile, WorldConfig, WorldGen, world_hash,
};

#[test]
fn edge_flood_drains_into_ocean_ring() {
    let mut sim = Sim::new();
    // A shelf open to the west edge of the world, and one open to the east over the sea.
    sim.basin(v(0, 40, 22), v(12, 46, 23));
    sim.basin(v(30, 60, 22), v(40, 62, 23));
    for y in 60..=62 {
        sim.open(v(41, y, 22));
    }
    for y in 40..=46 {
        for x in 0..=3 {
            sim.water(v(x, y, 22), 7);
        }
    }
    for y in 60..=62 {
        sim.water(v(39, y, 22), 7);
        sim.water(v(40, y, 22), 7);
    }
    sim.ticks(300);
    let west = sum(&mut sim, v(0, 40, 22), v(12, 46, 23));
    let east = sum(&mut sim, v(30, 60, 22), v(41, 62, 23));
    assert!(
        west < 196 * 2 / 3,
        "water ran off the west edge: {west} of 196 left"
    );
    for y in 40..=46 {
        assert!(
            sim.depth(v(0, y, 22)) <= 1,
            "the edge tile drains into the void"
        );
    }
    assert!(east < 42 - 6, "water fell into the sea: {east} of 42 left");
    for y in 60..=62 {
        assert!(sim.depth(v(41, y, 22)) <= 1, "the lip drains over the edge");
    }
    let sea = sim.store.tile(&sim.world_gen, v(5, 43, 10));
    assert_eq!(
        (sea.liquid_kind(), sea.liquid_depth()),
        (LiquidKind::Water, 7)
    );
    let inside = |c: &ChunkCoord| c.0.cmpge(IVec3::ZERO).all();
    assert!(
        sim.store.modified().all(|(c, _)| inside(&c)),
        "nothing is written outside"
    );
    assert!(!sim.store.contains(ChunkCoord(v(-1, 1, 0))));
}

#[test]
fn flow_into_ungenerated_chunk_matches_pregenerated() {
    // On generated land, water poured two tiles from a chunk border runs over the ground into the
    // next chunk, which one run generates only when the water arrives.
    let config = WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    };
    let build = |pregenerate: bool| {
        let mut sim = Sim::with(7, config.clone());
        let land = |x: i32, y: i32| {
            let ground = sim.world_gen.surface_level(x, y);
            ground > 40 && sim.world_gen.surface_level(x + 2, y) <= ground
        };
        let (x, y) = (28..36)
            .flat_map(|cx| (900..1100).step_by(7).map(move |y| (cx * 32 - 2, y)))
            .find(|(x, y)| land(*x, *y))
            .expect("land two tiles west of a chunk border");
        let ground = sim.world_gen.surface_level(x, y);
        let far = ChunkCoord::of(v(x + 2, y, ground));
        for z in ground + 1..=ground + 4 {
            for dy in -1..=1 {
                sim.water(v(x, y + dy, z), 7);
            }
        }

        // Recover only the edited source chunks, as when loading a save into a fresh cache.
        // The setup edits themselves wake neighbouring chunks.
        for (coord, chunk) in std::mem::take(&mut sim.store).modified() {
            sim.store.insert_loaded(coord, chunk.clone());
        }
        if pregenerate {
            for dz in -1..=1 {
                let coord = ChunkCoord(far.0 + IVec3::new(0, 0, dz));
                let _ = sim.store.tile(&sim.world_gen, coord.origin());
            }
        }
        assert_eq!(
            sim.store.contains(far),
            pregenerate,
            "the far chunk starts ungenerated"
        );
        sim.ticks(150);
        assert!(
            sim.store.modified().any(|(c, _)| c.0.x == far.0.x),
            "water crossed the border"
        );
        sim.store.content_hash()
    };
    assert_eq!(build(false), build(true));
}

#[test]
fn settled_chunk_is_skipped_until_woken() {
    let mut sim = Sim::new();
    let (min, max) = (v(150, 150, 22), v(154, 154, 23));
    sim.basin(min, max);
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            sim.water(v(x, y, 22), 3);
        }
    }
    sim.ticks(30);
    let coord = ChunkCoord::of(min);
    assert!(
        !sim.store.unsettled().contains(&coord),
        "a level basin settles"
    );
    let pos = v(152, 152, 23);
    let index = ChunkCoord::local_index(pos);
    let raised = sim
        .store
        .tile(&sim.world_gen, pos)
        .with_liquid(LiquidKind::Water, 7);
    sim.store
        .entry(&sim.world_gen, coord)
        .chunk
        .set(index, raised);
    sim.ticks(5);
    assert_eq!(sim.depth(pos), 7, "settled chunks are not simulated");
    sim.store.wake(&sim.world_gen, coord);
    sim.tick();
    assert!(sim.depth(pos) < 7, "a woken chunk flows again");
}

#[test]
fn flooding_continues_with_no_view() {
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed: 1,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 1,
            config: common::config(),
        },
        LiquidPlugin,
    ));
    app.update();
    app.world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            let world_gen = world.resource::<WorldGen>();
            let registry = world.resource::<MaterialRegistry>();
            let granite = Tile::new(
                registry.index_of("noumena.base:granite").unwrap(),
                noumena_world::Shape::Solid,
            );
            for y in 199..=213 {
                for x in 199..=213 {
                    store.set_tile(world_gen, v(x, y, 21), granite);
                }
            }
            let water = store
                .tile(world_gen, v(206, 206, 22))
                .with_liquid(LiquidKind::Water, 7);
            for z in 22..=29 {
                for (x, y) in [(205, 205), (206, 205), (205, 206), (206, 206)] {
                    store.set_tile(world_gen, v(x, y, z), water);
                }
            }
        });
    assert!(app.world().resource::<ViewChunks>().0.is_empty());
    let hash = |app: &mut App| {
        let world = app.world();
        world_hash(
            world.resource::<WorldGen>(),
            world.resource::<MaterialRegistry>(),
            world.resource::<ChunkStore>(),
        )
    };
    let mut last = hash(&mut app);
    for tick in 0..8 {
        app.update();
        let now = hash(&mut app);
        assert_ne!(
            now, last,
            "the world changed on tick {tick} with nobody watching"
        );
        last = now;
    }
}
