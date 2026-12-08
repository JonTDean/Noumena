//! The continent map: coarse elevation, climate, biomes and rivers at one sample per 8 × 8 tiles,
//! generated once per world and saved with it. Chunk generation reads it through [`ContinentMap::sample`].

mod bytes;
mod rivers;

use super::noise::fbm2;
use super::sub_seed;
use super::words::WorldTraits;
use crate::config::WorldConfig;

/// Tiles per continent cell, along each axis.
pub const CELL_TILES: u32 = 8;
/// Cells from the map edge that are always ocean.
pub const BORDER_CELLS: u32 = 16;
/// Cells over which land rises from the ocean ring to full height.
const FALLOFF_CELLS: f64 = 48.0;
/// The ocean ring's depth below sea level, in levels.
const OCEAN_FLOOR: f64 = -14.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Biome {
    Ocean,
    Beach,
    Grassland,
    Forest,
    Desert,
    Tundra,
    Mountain,
}

const BIOMES: [Biome; 7] = [
    Biome::Ocean,
    Biome::Beach,
    Biome::Grassland,
    Biome::Forest,
    Biome::Desert,
    Biome::Tundra,
    Biome::Mountain,
];

/// The continent at one tile position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellSample {
    /// Levels above (positive) or below (negative) sea level, interpolated between cells.
    pub elevation: f64,
    pub temperature: i8,
    pub moisture: u8,
    pub biome: Biome,
    pub river: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContinentMap {
    pub cell: u32,
    pub cells_x: u32,
    pub cells_y: u32,
    /// Levels relative to sea level; negative cells are under water.
    pub elevation: Vec<i16>,
    /// Degrees, roughly Celsius.
    pub temperature: Vec<i8>,
    pub moisture: Vec<u8>,
    pub biome: Vec<Biome>,
    pub river: Vec<bool>,
}

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// A cell's centre, in tiles.
fn centre(c: u32) -> f64 {
    f64::from(c * CELL_TILES + CELL_TILES / 2)
}

struct Shape {
    seeds: [u64; 4],
    cells_x: u32,
    cells_y: u32,
    elevation_bias: f64,
    mountain_scale: f64,
}

impl Shape {
    /// Unclamped elevation in levels: broad continents, detail, and ridged mountains on high ground,
    /// pulled down to the ocean floor near the map edge.
    fn elevation(&self, cx: u32, cy: u32) -> f64 {
        let edge = cx
            .min(cy)
            .min(self.cells_x - 1 - cx)
            .min(self.cells_y - 1 - cy);
        if edge < BORDER_CELLS {
            return OCEAN_FLOOR;
        }
        let (x, y) = (centre(cx), centre(cy));
        // A noisy distance from the edge gives the coast bays and headlands instead of a square.
        let coast = f64::from(edge) + fbm2(self.seeds[3], x / 320.0, y / 320.0, 3) * 28.0;
        let continental = fbm2(self.seeds[0], x / 1400.0, y / 1400.0, 5);
        let detail = fbm2(self.seeds[1], x / 260.0, y / 260.0, 4);
        let ridge = 1.0 - fbm2(self.seeds[2], x / 700.0, y / 700.0, 4).abs();
        let mountains = ridge * ridge * ridge * ridge * (continental * 2.5).clamp(0.0, 1.0);
        let land = (0.12 + continental * 1.5 + detail * 0.3) * 12.0
            + self.elevation_bias
            + mountains * 18.0 * self.mountain_scale;
        let rise = smoothstep(((coast - f64::from(BORDER_CELLS)) / FALLOFF_CELLS).clamp(0.0, 1.0));
        OCEAN_FLOOR + (land - OCEAN_FLOOR) * rise
    }
}

fn classify(elevation: i16, temperature: i8, moisture: u8, coastal: bool) -> Biome {
    match () {
        () if elevation < 0 => Biome::Ocean,
        () if coastal && elevation <= 1 => Biome::Beach,
        () if elevation >= 15 => Biome::Mountain,
        () if temperature < -6 => Biome::Tundra,
        () if temperature > 16 && moisture < 112 => Biome::Desert,
        () if moisture > 140 => Biome::Forest,
        () => Biome::Grassland,
    }
}

impl ContinentMap {
    /// Generates the continent for `seed`. Cells within [`BORDER_CELLS`] of the edge are ocean.
    #[must_use]
    pub fn generate(seed: u64, config: &WorldConfig) -> ContinentMap {
        Self::generate_with_traits(seed, config, WorldTraits::default())
    }

    /// Generates the continent for `seed` shaped by word-derived [`WorldTraits`].
    #[must_use]
    pub fn generate_with_traits(
        seed: u64,
        config: &WorldConfig,
        traits: WorldTraits,
    ) -> ContinentMap {
        let (cells_x, cells_y) = (config.width / CELL_TILES, config.depth / CELL_TILES);
        let low = (2.0 - f64::from(config.sea_level)).min(-1.0);
        let high = (f64::from(config.levels) - f64::from(config.sea_level) - 2.0).max(0.0);
        let shape = Shape {
            seeds: ["continent", "detail", "ridge", "coast"].map(|l| sub_seed(seed, l)),
            cells_x,
            cells_y,
            elevation_bias: traits.elevation_bias,
            mountain_scale: traits.mountain_scale,
        };
        let mut elevation = Vec::with_capacity((cells_x * cells_y) as usize);
        for cy in 0..cells_y {
            for cx in 0..cells_x {
                elevation.push(shape.elevation(cx, cy).clamp(low, high).floor() as i16);
            }
        }
        let river = rivers::carve(sub_seed(seed, "river"), cells_x, &mut elevation);
        let (heat, wet) = (sub_seed(seed, "temperature"), sub_seed(seed, "moisture"));
        let mut map = ContinentMap {
            cell: CELL_TILES,
            cells_x,
            cells_y,
            temperature: Vec::with_capacity(elevation.len()),
            moisture: Vec::with_capacity(elevation.len()),
            biome: Vec::with_capacity(elevation.len()),
            elevation,
            river,
        };
        for cy in 0..cells_y {
            for cx in 0..cells_x {
                let (x, y) = (centre(cx), centre(cy));
                let elev = map.elevation[map.index(cx, cy)];
                let t = -10.0
                    + 46.0 * (f64::from(cy) / f64::from(cells_y))
                    + fbm2(heat, x / 900.0, y / 900.0, 3) * 8.0
                    + f64::from(traits.temp_offset);
                let temperature = (t - f64::from(elev.max(0)) * 0.8)
                    .clamp(-60.0, 60.0)
                    .floor() as i8;
                let m = (0.5 + 0.9 * fbm2(wet, x / 800.0, y / 800.0, 4)) * 255.0
                    + f64::from(traits.moisture_offset);
                let moisture = m.clamp(0.0, 255.0).floor() as u8;
                let biome = classify(elev, temperature, moisture, map.coastal(cx, cy));
                map.temperature.push(temperature);
                map.moisture.push(moisture);
                map.biome.push(biome);
            }
        }
        map
    }

    fn index(&self, cx: u32, cy: u32) -> usize {
        (cy * self.cells_x + cx) as usize
    }

    /// Whether any cell within two cells is under water.
    fn coastal(&self, cx: u32, cy: u32) -> bool {
        let (x0, y0) = (cx.saturating_sub(2), cy.saturating_sub(2));
        let (x1, y1) = (
            (cx + 2).min(self.cells_x - 1),
            (cy + 2).min(self.cells_y - 1),
        );
        (y0..=y1).any(|y| (x0..=x1).any(|x| self.elevation[self.index(x, y)] < 0))
    }

    /// The cell containing a tile, clamped so positions outside the world read the border ocean.
    fn cell_of(&self, x: i32, y: i32) -> (u32, u32) {
        let clamp = |v: i32, cells: u32| v.div_euclid(CELL_TILES as i32).clamp(0, cells as i32 - 1);
        (clamp(x, self.cells_x) as u32, clamp(y, self.cells_y) as u32)
    }

    #[must_use]
    pub fn sample(&self, x: i32, y: i32) -> CellSample {
        let (cx, cy) = self.cell_of(x, y);
        let index = self.index(cx, cy);
        CellSample {
            elevation: self.elevation_at(x, y),
            temperature: self.temperature[index],
            moisture: self.moisture[index],
            biome: self.biome[index],
            river: self.river[index],
        }
    }

    /// Elevation at a tile, bilinear between cell centres (which sit at tile `8c + 4`).
    #[must_use]
    pub fn elevation_at(&self, x: i32, y: i32) -> f64 {
        let axis = |v: i32, cells: u32| {
            let f = ((f64::from(v) - 4.0) / 8.0).clamp(0.0, f64::from(cells - 1));
            let c0 = f.floor() as u32;
            (c0, (c0 + 1).min(cells - 1), f - f64::from(c0))
        };
        let ((x0, x1, tx), (y0, y1, ty)) = (axis(x, self.cells_x), axis(y, self.cells_y));
        let at = |cx: u32, cy: u32| f64::from(self.elevation[self.index(cx, cy)]);
        let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * tx;
        let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * tx;
        top + (bottom - top) * ty
    }
}
