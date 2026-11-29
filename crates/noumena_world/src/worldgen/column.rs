//! One column of a chunk: its ground level from the continent map plus detail noise, and whether it
//! lies in the ocean ring.

use super::WorldGen;
use super::continent::{BORDER_CELLS, Biome, CELL_TILES};
use super::noise::fbm2;
use crate::config::WorldConfig;

/// Tiles from the edge that hold only the ocean ring's basalt and water: one cell short of the
/// ring, so elevation here interpolates between ocean cells only.
const RING_TILES: i32 = ((BORDER_CELLS - 1) * CELL_TILES) as i32;

/// Whether a column lies in the ocean ring (or outside the world).
pub(crate) fn in_ring(config: &WorldConfig, x: i32, y: i32) -> bool {
    let (w, d) = (config.width as i32, config.depth as i32);
    x < RING_TILES || y < RING_TILES || x >= w - RING_TILES || y >= d - RING_TILES
}

pub(super) struct Column {
    /// The level of the ground's `Floor` tile.
    pub(super) ground: i32,
    /// The highest level holding water, or `ground - 1` for a dry column.
    pub(super) water_top: i32,
    pub(super) ring: bool,
    pub(super) biome: Biome,
    pub(super) high: bool,
}

pub(super) fn column(world_gen: &WorldGen, x: i32, y: i32) -> Column {
    let config = &world_gen.config;
    let sea = config.sea_level as i32;
    let ring = in_ring(config, x, y);
    let sample = world_gen.continent.sample(x, y);
    let detail = fbm2(
        world_gen.seeds.surface,
        f64::from(x) / 24.0,
        f64::from(y) / 24.0,
        3,
    ) * 1.5;
    let raw = (f64::from(sea) + sample.elevation + detail).floor() as i32;
    let ground = raw.clamp(1, config.levels as i32 - 2);
    let water_top = match () {
        () if ground < sea => sea - 1,
        () => ground - 1,
    };
    let high = sample.elevation >= 17.0;
    Column {
        ground,
        water_top,
        ring,
        biome: sample.biome,
        high,
    }
}
