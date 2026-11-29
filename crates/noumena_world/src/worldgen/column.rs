//! One column of a chunk: its ground level from the continent map plus detail noise, and whether it
//! lies in the ocean ring.

use super::WorldGen;
use super::continent::{BORDER_CELLS, CELL_TILES};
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

/// The level of the ground's `Floor` tile.
pub(super) fn ground(world_gen: &WorldGen, x: i32, y: i32) -> i32 {
    let config = &world_gen.config;
    let elevation = world_gen.continent.elevation_at(x, y);
    let detail = fbm2(
        world_gen.seeds.surface,
        f64::from(x) / 24.0,
        f64::from(y) / 24.0,
        3,
    ) * 1.5;
    let raw = (f64::from(config.sea_level) + elevation + detail).floor() as i32;
    raw.clamp(1, config.levels as i32 - 2)
}
