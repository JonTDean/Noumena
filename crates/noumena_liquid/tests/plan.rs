//! The planner on its own: the transfers one tick would make, before anything is applied.

use bevy_math::IVec3;
use noumena_liquid::{Transfer, plan};
use noumena_world::{
    ChunkCoord, ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen,
};

struct World {
    world_gen: WorldGen,
    registry: MaterialRegistry,
    store: ChunkStore,
}

impl World {
    fn new() -> World {
        let config = WorldConfig {
            width: 256,
            depth: 256,
            levels: 32,
            surface_level: 20,
            sea_level: 20,
        };
        let mut registry = MaterialRegistry::default();
        let world_gen = WorldGen::new(1, config, &mut registry).unwrap();
        World {
            world_gen,
            registry,
            store: ChunkStore::default(),
        }
    }

    fn put(&mut self, pos: IVec3, name: &str, shape: Shape, depth: u8) {
        let material = self
            .registry
            .index_of(&format!("noumena.base:{name}"))
            .unwrap();
        let kind = if depth > 0 {
            LiquidKind::Water
        } else {
            LiquidKind::None
        };
        let tile = Tile::new(material, shape).with_liquid(kind, depth);
        self.store.set_tile(&self.world_gen, pos, tile);
    }

    fn wall(&mut self, pos: IVec3) {
        self.put(pos, "granite", Shape::Solid, 0);
    }

    fn water(&mut self, pos: IVec3, depth: u8) {
        self.put(pos, "air", Shape::Open, depth);
    }

    fn plan(&mut self, chunks: &[ChunkCoord]) -> Vec<Transfer> {
        plan(&mut self.store, &self.world_gen, chunks)
    }
}

fn v(x: i32, y: i32, z: i32) -> IVec3 {
    IVec3::new(x, y, z)
}

/// Walls on the four sides of `pos` except `open`, and a floor below `pos`.
fn enclose(world: &mut World, pos: IVec3, open: &[IVec3]) {
    for side in [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y] {
        if !open.contains(&side) {
            world.wall(pos + side);
        }
    }
}

#[test]
fn fall_fills_below_before_spreading() {
    let mut world = World::new();
    let (top, bottom) = (v(40, 40, 23), v(40, 40, 22));
    world.wall(bottom - IVec3::Z);
    enclose(&mut world, top, &[]);
    enclose(&mut world, bottom, &[]);
    world.water(bottom, 4);
    world.water(top, 5);
    let transfers = world.plan(&[ChunkCoord::of(top)]);
    assert_eq!(
        transfers,
        vec![Transfer {
            from: top,
            to: bottom,
            amount: 3
        }]
    );
}

#[test]
fn destination_rejects_spreads_it_cannot_hold() {
    let mut world = World::new();
    let centre = v(50, 50, 22);
    for pos in [
        centre,
        centre + IVec3::NEG_Y,
        centre + IVec3::X,
        centre + IVec3::Y,
    ] {
        world.wall(pos - IVec3::Z);
    }
    enclose(&mut world, centre, &[IVec3::NEG_Y, IVec3::X, IVec3::Y]);
    for side in [IVec3::NEG_Y, IVec3::X, IVec3::Y] {
        let source = centre + side;
        enclose(&mut world, source, &[-side]);
        world.water(source, 7);
    }
    world.water(centre, 5);
    let into_centre = |t: &Transfer| t.to == centre;
    let transfers = world.plan(&[ChunkCoord::of(centre)]);
    assert!(
        !transfers.iter().any(into_centre),
        "three spreads don't fit in two: {transfers:?}"
    );
    world.water(centre, 4);
    let transfers = world.plan(&[ChunkCoord::of(centre)]);
    assert_eq!(
        transfers.iter().filter(|t| into_centre(t)).count(),
        3,
        "three fit in three"
    );
}

#[test]
fn water_spreads_off_the_world_edge() {
    let mut world = World::new();
    let edge = v(0, 50, 22);
    world.wall(edge - IVec3::Z);
    enclose(&mut world, edge, &[IVec3::NEG_X]);
    world.water(edge, 3);
    let transfers = world.plan(&[ChunkCoord::of(edge)]);
    assert_eq!(
        transfers,
        vec![Transfer {
            from: edge,
            to: v(-1, 50, 22),
            amount: 1
        }]
    );
}

#[test]
fn plan_ignores_visit_order() {
    let mut world = World::new();
    for y in 10..=14 {
        for x in 28..=36 {
            world.wall(v(x, y, 21));
        }
    }
    for (x, depth) in [(30, 7), (31, 7), (32, 6), (33, 2)] {
        world.water(v(x, 12, 22), depth);
    }
    let (west, east) = (ChunkCoord::of(v(31, 12, 22)), ChunkCoord::of(v(32, 12, 22)));
    assert_ne!(west, east);
    let key = |t: &Transfer| (t.from.to_array(), t.to.to_array(), t.amount);
    let mut forward = world.plan(&[west, east]);
    let mut backward = world.plan(&[east, west]);
    forward.sort_by_key(key);
    backward.sort_by_key(key);
    assert_eq!(forward, backward);
    assert!(!forward.is_empty());
}
