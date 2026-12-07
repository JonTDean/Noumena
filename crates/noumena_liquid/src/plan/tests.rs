use super::*;
use noumena_world::{MaterialRegistry, WorldConfig};

fn generator() -> WorldGen {
    WorldGen::new(
        42,
        WorldConfig {
            width: 512,
            depth: 512,
            levels: 64,
            surface_level: 20,
            sea_level: 20,
        },
        &mut MaterialRegistry::default(),
    )
    .unwrap()
}

#[test]
fn ocean_interior_is_not_planned_as_moving_water() {
    let generator = generator();
    let mut store = ChunkStore::default();
    let coord = ChunkCoord(IVec3::ZERO);
    let tile = Tile::new(noumena_world::MaterialIndex(0), Shape::Open)
        .with_liquid(LiquidKind::Water, MAX_DEPTH);
    store.insert_loaded(coord, Chunk::Uniform(tile));
    assert!(water_tiles(&mut store, &generator, &[coord]).is_empty());
    assert!(plan(&mut store, &generator, &[coord]).is_empty());
}

#[test]
fn reservoir_boundary_still_supplies_an_inland_opening() {
    let generator = generator();
    let mut store = ChunkStore::default();
    let source = IVec3::new(119, 128, 18);
    let goal = source + IVec3::X;
    assert!(generator.is_ocean_reservoir(source));
    assert!(!generator.is_ocean_reservoir(goal));
    let solid = Tile::new(noumena_world::MaterialIndex(1), Shape::Solid);
    store.insert_loaded(ChunkCoord::of(source), Chunk::Uniform(solid));
    store.set_tile(
        &generator,
        source,
        Tile::new(noumena_world::MaterialIndex(0), Shape::Open)
            .with_liquid(LiquidKind::Water, MAX_DEPTH),
    );
    store.set_tile(
        &generator,
        goal,
        Tile::new(noumena_world::MaterialIndex(0), Shape::Open),
    );
    let result = plan(&mut store, &generator, &[ChunkCoord::of(source)]);
    assert_eq!(
        result,
        vec![Transfer {
            from: source,
            to: goal,
            amount: 1
        }]
    );
}
