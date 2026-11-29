//! Rivers: every land cell drains towards the sea along a priority-flood drainage tree, and rivers
//! follow that tree from high sources, carving their beds so they never run uphill.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::worldgen::noise::lattice;

const NEIGHBOURS: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];
/// Sources start at or above this elevation, in levels.
const SOURCE_MIN: i16 = 8;
/// A high cell becomes a source when its lattice value is above this (about 0.25% of them).
const SOURCE_THRESHOLD: f64 = 0.995;

/// For each cell, the neighbour it drains to. Water cells (below sea level) drain to themselves.
/// Priority flood: cells are reached from the sea in order of the lowest spill height, with ties
/// broken by index so the result is deterministic.
fn drainage(cells_x: u32, elevation: &[i16]) -> Vec<usize> {
    let width = cells_x as i64;
    let height = elevation.len() as i64 / width;
    let mut receiver: Vec<usize> = (0..elevation.len()).collect();
    let mut seen: Vec<bool> = elevation.iter().map(|e| *e < 0).collect();
    let mut heap: BinaryHeap<Reverse<(i16, usize)>> = elevation
        .iter()
        .enumerate()
        .filter(|(_, e)| **e < 0)
        .map(|(i, e)| Reverse((*e, i)))
        .collect();
    while let Some(Reverse((level, index))) = heap.pop() {
        let (x, y) = (index as i64 % width, index as i64 / width);
        for (dx, dy) in NEIGHBOURS {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= width || ny >= height {
                continue;
            }
            let next = (ny * width + nx) as usize;
            if !seen[next] {
                seen[next] = true;
                receiver[next] = index;
                heap.push(Reverse((elevation[next].max(level), next)));
            }
        }
    }
    receiver
}

/// Marks river cells and lowers each river cell's downstream neighbour to at most its own height,
/// so every river has a non-increasing path to water.
pub(super) fn carve(seed: u64, cells_x: u32, elevation: &mut [i16]) -> Vec<bool> {
    let receiver = drainage(cells_x, elevation);
    let mut river = vec![false; elevation.len()];
    let width = cells_x as usize;
    for source in 0..elevation.len() {
        let (x, y) = ((source % width) as i64, (source / width) as i64);
        if elevation[source] < SOURCE_MIN || lattice(seed, x, y, 0) <= SOURCE_THRESHOLD {
            continue;
        }
        let mut current = source;
        while elevation[current] >= 0 && receiver[current] != current {
            river[current] = true;
            let next = receiver[current];
            if elevation[next] >= 0 {
                elevation[next] = elevation[next].min(elevation[current]);
            }
            current = next;
        }
    }
    river
}
