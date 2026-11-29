//! One column of a chunk: its ground level from the continent map plus detail noise, whether it lies
//! in the ocean ring, and whether a river channel runs through it.

use super::WorldGen;
use super::continent::{BORDER_CELLS, Biome, CELL_TILES, ContinentMap};
use super::noise::fbm2;
use crate::config::WorldConfig;

/// Tiles from the edge that hold only the ocean ring's basalt and water: one cell short of the
/// ring, so elevation here interpolates between ocean cells only.
const RING_TILES: i32 = ((BORDER_CELLS - 1) * CELL_TILES) as i32;
/// River channels are about three tiles wide (half-width 1.5, squared).
const CHANNEL_HALF_WIDTH_SQ: f64 = 2.25;
const NEIGHBOURS: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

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
    pub(super) channel: bool,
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
    let channel = !ring && sample.river && in_channel(&world_gen.continent, x, y);
    let raw = (f64::from(sea) + sample.elevation + detail).floor() as i32 - i32::from(channel);
    let ground = raw.clamp(1, config.levels as i32 - 2);
    let water_top = match () {
        () if ground < sea => sea - 1,
        () if channel => ground,
        () => ground - 1,
    };
    let high = sample.elevation >= 17.0;
    Column {
        ground,
        water_top,
        ring,
        channel,
        biome: sample.biome,
        high,
    }
}

/// Squared distance from `p` to the segment `a`–`b`.
fn segment_distance_sq(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    let (abx, aby) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * abx + (p.1 - a.1) * aby) / (abx * abx + aby * aby)).clamp(0.0, 1.0);
    let (dx, dy) = (a.0 + abx * t - p.0, a.1 + aby * t - p.1);
    dx * dx + dy * dy
}

/// A river cell's channel runs from its centre towards each neighbouring river or water cell.
fn in_channel(map: &ContinentMap, x: i32, y: i32) -> bool {
    let cell = CELL_TILES as i32;
    let (cx, cy) = (x.div_euclid(cell), y.div_euclid(cell));
    let centre = |c: i32| f64::from(c * cell + cell / 2);
    NEIGHBOURS.iter().any(|(dx, dy)| {
        let (nx, ny) = (cx + dx, cy + dy);
        let inside = nx >= 0 && ny >= 0 && nx < map.cells_x as i32 && ny < map.cells_y as i32;
        let n = (ny * map.cells_x as i32 + nx) as usize;
        inside
            && (map.river[n] || map.elevation[n] < 0)
            && segment_distance_sq(
                (centre(cx), centre(cy)),
                (centre(nx), centre(ny)),
                (f64::from(x), f64::from(y)),
            ) <= CHANNEL_HALF_WIDTH_SQ
    })
}
