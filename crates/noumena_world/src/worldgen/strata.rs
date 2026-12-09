//! Chunk generation: the tiles of a chunk as a pure function of the generator and the chunk's
//! coordinate. Each column gets a ground level from the continent map plus detail noise; below it
//! come soil, layered rock, caves and ore veins, and above it air or water.

use bevy_math::IVec3;

use super::column::Column;
use super::continent::Biome;
use super::noise::{value2, value3};
use super::{BaseMats, WorldGen};
use crate::chunk::Chunk;
use crate::config::{CHUNK_SIZE_XY, CHUNK_SIZE_Z, CHUNK_TILES, ChunkCoord};
use crate::tile::{LiquidKind, MaterialIndex, Shape, Tile};

const CAVE_THRESHOLD: f64 = 0.62;
const ORE_THRESHOLD: f64 = 0.8;

fn wet(tile: Tile, wet: bool) -> Tile {
    if wet {
        tile.with_liquid(LiquidKind::Water, 7)
    } else {
        tile
    }
}

fn surface_material(m: &BaseMats, column: &Column) -> MaterialIndex {
    match column.biome {
        _ if column.channel => m.gravel,
        _ if column.water_top >= column.ground => m.sand,
        Biome::Ocean | Biome::Beach | Biome::Desert => m.sand,
        Biome::Tundra => m.snow,
        Biome::Mountain if column.high => m.snow,
        Biome::Mountain => m.gravel,
        Biome::Grassland | Biome::Forest => m.grass,
    }
}

fn soil_material(m: &BaseMats, column: &Column, z: i32) -> MaterialIndex {
    match column.biome {
        Biome::Ocean | Biome::Beach | Biome::Desert => m.sand,
        Biome::Mountain => m.granite,
        _ if z == column.ground - 1 => m.soil,
        _ => m.clay,
    }
}

fn is_cave(world_gen: &WorldGen, pos: IVec3) -> bool {
    let p = pos.as_dvec3();
    value3(world_gen.seeds.cave, p.x / 18.0, p.y / 18.0, p.z / 5.0) > CAVE_THRESHOLD
}

/// The level up to which caves in this column are flooded.
fn aquifer(world_gen: &WorldGen, x: i32, y: i32) -> i32 {
    (12.0
        + value2(
            world_gen.seeds.aquifer,
            f64::from(x) / 90.0,
            f64::from(y) / 90.0,
        ) * 8.0)
        .floor() as i32
}

fn rock(world_gen: &WorldGen, pos: IVec3) -> MaterialIndex {
    let (m, seeds, p) = (&world_gen.mats, &world_gen.seeds, pos.as_dvec3());
    let ore_threshold =
        (ORE_THRESHOLD - (world_gen.traits.ore_abundance - 1.0) * 0.14).clamp(0.55, 0.92);
    for ((material, low, high), seed) in m.ores.iter().zip(seeds.ores) {
        if (*low..=*high).contains(&pos.z)
            && value3(seed, p.x / 5.0, p.y / 5.0, p.z / 3.0) > ore_threshold
        {
            return *material;
        }
    }
    let band = |seed: u64, scale: f64| value2(seed, p.x / scale, p.y / scale);
    match p.z {
        z if z < 12.0 + band(seeds.strata[0], 150.0) * 3.0 => m.basalt,
        z if z < 24.0 + band(seeds.strata[1], 150.0) * 3.0 => m.granite,
        _ if band(seeds.strata[2], 220.0) > 0.0 => m.limestone,
        _ => m.sandstone,
    }
}

fn tile(world_gen: &WorldGen, column: &Column, pos: IVec3) -> Tile {
    let m = &world_gen.mats;
    let (z, ground) = (pos.z, column.ground);
    let shape = if z == ground {
        Shape::Floor
    } else {
        Shape::Solid
    };
    match () {
        () if !world_gen.in_world(pos) => world_gen.outside_tile(pos),
        () if z == 0 => Tile::new(m.basalt, Shape::Solid),
        () if z > ground => wet(Tile::new(m.air, Shape::Open), z <= column.water_top),
        () if column.ring => wet(Tile::new(m.basalt, shape), z <= column.water_top),
        () if z == ground => wet(
            Tile::new(surface_material(m, column), shape),
            z <= column.water_top,
        ),
        () if z >= ground - 2 => Tile::new(soil_material(m, column, z), Shape::Solid),
        () if is_cave(world_gen, pos) => {
            let floor = z == 1 || !is_cave(world_gen, pos - IVec3::Z);
            let shape = if floor { Shape::Floor } else { Shape::Open };
            wet(
                Tile::new(m.air, shape),
                z <= aquifer(world_gen, pos.x, pos.y),
            )
        }
        () => Tile::new(rock(world_gen, pos), Shape::Solid),
    }
}

/// Generates one chunk. Pure: the same generator and coordinate always give the same tiles, in
/// whichever order chunks are generated. The result is normalised.
#[must_use]
pub fn generate_chunk(world_gen: &WorldGen, coord: ChunkCoord) -> Chunk {
    let origin = coord.origin();
    let mut tiles = Box::new([Tile::default(); CHUNK_TILES]);
    for ly in 0..CHUNK_SIZE_XY {
        for lx in 0..CHUNK_SIZE_XY {
            let (x, y) = (origin.x + lx, origin.y + ly);
            let column = super::column::column(world_gen, x, y);
            for lz in 0..CHUNK_SIZE_Z {
                let pos = IVec3::new(x, y, origin.z + lz);
                tiles[ChunkCoord::local_index(pos)] = tile(world_gen, &column, pos);
            }
        }
    }
    Chunk::Dense(tiles).normalized()
}
