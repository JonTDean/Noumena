use std::collections::{BTreeSet, VecDeque};
use std::time::Instant;

use noumena_world::noise::{fbm2, lattice, value2, value3};
use noumena_world::{Biome, ContinentMap, WorldConfig};

/// A quarter-size world: 256 × 256 cells, enough for the properties that don't need the full map.
fn small() -> WorldConfig {
    WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    }
}

#[test]
fn noise_is_pure() {
    assert_eq!(
        lattice(7, -3, 9, 2).to_bits(),
        lattice(7, -3, 9, 2).to_bits()
    );
    assert_ne!(lattice(7, -3, 9, 2), lattice(8, -3, 9, 2));
    assert_eq!(
        value2(7, 1.25, -8.5).to_bits(),
        value2(7, 1.25, -8.5).to_bits()
    );
    assert_eq!(
        value3(7, 1.25, -8.5, 3.75).to_bits(),
        value3(7, 1.25, -8.5, 3.75).to_bits()
    );
    assert_eq!(
        fbm2(7, 10.1, 20.2, 5).to_bits(),
        fbm2(7, 10.1, 20.2, 5).to_bits()
    );
    assert_eq!(
        value2(7, 3.0, 4.0),
        lattice(7, 3, 4, 0),
        "value noise passes through the lattice"
    );
}

#[test]
fn noise_in_range() {
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for i in -60..60 {
        for j in -60..60 {
            let (x, y) = (f64::from(i) * 0.37, f64::from(j) * 0.41);
            let samples = [
                lattice(1, i64::from(i), i64::from(j), 5),
                value2(1, x, y),
                value3(1, x, y, x - y),
                fbm2(1, x, y, 6),
            ];
            for v in samples {
                assert!((-1.0..=1.0).contains(&v), "{v} out of range at ({x}, {y})");
                low = low.min(v);
                high = high.max(v);
            }
        }
    }
    assert!(
        low < -0.5 && high > 0.5,
        "noise should span its range, got {low}..{high}"
    );
}

#[test]
fn same_seed_same_map() {
    let a = ContinentMap::generate(11, &small());
    let b = ContinentMap::generate(11, &small());
    assert_eq!((a.cell, a.cells_x, a.cells_y), (8, 256, 256));
    assert_eq!(a.to_bytes(), b.to_bytes());
}

#[test]
fn different_seed_different_map() {
    let a = ContinentMap::generate(11, &small());
    let b = ContinentMap::generate(12, &small());
    assert_ne!(a.elevation, b.elevation);
}

#[test]
fn border_ring_is_ocean() {
    let map = ContinentMap::generate(3, &small());
    for cy in 0..map.cells_y {
        for cx in 0..map.cells_x {
            let edge = cx
                .min(cy)
                .min(map.cells_x - 1 - cx)
                .min(map.cells_y - 1 - cy);
            let index = (cy * map.cells_x + cx) as usize;
            if edge < 16 {
                assert_eq!(map.biome[index], Biome::Ocean, "cell ({cx}, {cy})");
                assert!(map.elevation[index] < 0 && !map.river[index]);
            }
        }
    }
    let outside = map.sample(-50, 9000);
    assert_eq!(
        outside.biome,
        Biome::Ocean,
        "positions outside the world read as border ocean"
    );
}

#[test]
fn default_seed_has_at_least_four_land_biomes() {
    let map = ContinentMap::generate(0, &WorldConfig::default());
    assert_eq!((map.cells_x, map.cells_y), (512, 512));
    let land: BTreeSet<_> = map
        .biome
        .iter()
        .filter(|b| **b != Biome::Ocean)
        .map(|b| format!("{b:?}"))
        .collect();
    assert!(land.len() >= 4, "land biomes: {land:?}");
    let land_cells = map.biome.iter().filter(|b| **b != Biome::Ocean).count();
    let share = land_cells as f64 / map.biome.len() as f64;
    assert!((0.25..0.85).contains(&share), "land share {share}");
}

#[test]
fn rivers_reach_the_sea() {
    let map = ContinentMap::generate(0, &WorldConfig::default());
    let (w, h) = (map.cells_x as i64, map.cells_y as i64);
    let at = |x: i64, y: i64| (y * w + x) as usize;
    // Flood outwards from the ocean: a river cell drains if a neighbour that drains is no higher.
    let mut drains: Vec<bool> = map.biome.iter().map(|b| *b == Biome::Ocean).collect();
    let mut queue: VecDeque<(i64, i64)> = VecDeque::new();
    for y in 0..h {
        for x in 0..w {
            if drains[at(x, y)] {
                queue.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h {
                continue;
            }
            let n = at(nx, ny);
            if map.river[n] && !drains[n] && map.elevation[at(x, y)] <= map.elevation[n] {
                drains[n] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    let rivers = map.river.iter().filter(|r| **r).count();
    assert!(rivers > 50, "only {rivers} river cells");
    let stuck = (0..map.river.len())
        .filter(|&i| map.river[i] && !drains[i])
        .count();
    assert_eq!(
        stuck, 0,
        "{stuck} river cells have no downhill path to the sea"
    );
}

#[test]
fn bytes_round_trip() {
    let map = ContinentMap::generate(5, &small());
    let bytes = map.to_bytes();
    assert_eq!(ContinentMap::from_bytes(&bytes).unwrap(), map);
    assert!(ContinentMap::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    assert!(ContinentMap::from_bytes(b"not a continent").is_err());
    let mut bad_biome = bytes.clone();
    let biome_start = bytes.len() - 2 * map.biome.len();
    bad_biome[biome_start] = 200;
    assert!(ContinentMap::from_bytes(&bad_biome).is_err());
}

#[test]
fn sample_interpolates_elevation_between_cells() {
    let map = ContinentMap::generate(5, &small());
    // Cell centres sit at 8c + 4; halfway between two centres is the average of their elevations.
    let (cx, cy) = (128u32, 128u32);
    let here = f64::from(map.elevation[(cy * map.cells_x + cx) as usize]);
    let east = f64::from(map.elevation[(cy * map.cells_x + cx + 1) as usize]);
    let centre = (cx * 8 + 4) as i32;
    assert_eq!(map.elevation_at(centre, centre), here);
    let between = map.elevation_at(centre + 4, centre);
    assert!(
        (between - (here + east) / 2.0).abs() <= 0.0625,
        "{between} vs {here}/{east}"
    );
    assert_eq!(map.sample(centre, centre).elevation, here);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timing guard runs in release builds only")]
fn generate_takes_under_two_seconds() {
    let start = Instant::now();
    let _ = ContinentMap::generate(0, &WorldConfig::default());
    let elapsed = start.elapsed();
    assert!(elapsed.as_secs_f64() < 2.0, "generation took {elapsed:?}");
}
