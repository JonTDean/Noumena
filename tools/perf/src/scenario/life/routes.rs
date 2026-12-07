use super::super::{PerfResult, ScenarioError};
use bevy_math::IVec3;
use noumena_navigation::{NavigationBounds, NavigationMap};
use noumena_world::{
    Chunk, ChunkCoord, ChunkStore, MaterialIndex, MaterialRegistry, Shape, Tile, WorldConfig,
    WorldGen,
};
use std::time::{Duration, Instant};

const LANES: i32 = 12;
const ROUNDS: usize = 24;

pub(in crate::scenario) fn run(seed: u64) -> Result<PerfResult, ScenarioError> {
    let generator = WorldGen::new(
        seed,
        WorldConfig::default(),
        &mut MaterialRegistry::default(),
    )?;
    let mut store = ChunkStore::default();
    let bounds =
        NavigationBounds::clipped(&generator, IVec3::new(0, 0, 12), IVec3::new(63, 25, 17))?;
    let tile = |shape| Tile::new(MaterialIndex(0), shape);
    for c in bounds.required_chunks() {
        store.insert_loaded(c, Chunk::Uniform(tile(Shape::Solid)));
    }
    let mut endpoints = Vec::new();
    for i in 0..LANES {
        let y = i * 2;
        let start = IVec3::new(i, y, 15);
        let z = [16, 16, 13][(i % 3) as usize];
        let end = IVec3::new(63 - i, y, z);
        for x in start.x..=31 {
            store.set_tile(&generator, IVec3::new(x, y, 15), tile(Shape::Floor));
        }
        for x in 32..=end.x {
            store.set_tile(&generator, IVec3::new(x, y, z), tile(Shape::Floor));
        }
        match i % 3 {
            0 => {
                store.set_tile(&generator, IVec3::new(31, y, 15), tile(Shape::StairsUp));
                store.set_tile(&generator, IVec3::new(31, y, 16), tile(Shape::StairsDown));
            }
            1 => store.set_tile(&generator, IVec3::new(31, y, 15), tile(Shape::RampE)),
            _ => {
                for level in 14..=15 {
                    store.set_tile(&generator, IVec3::new(32, y, level), tile(Shape::Open));
                }
            }
        }
        endpoints.push((start, end));
    }
    let mut samples = Vec::new();
    let mut builds = Vec::new();
    let mut min_edges = usize::MAX;
    let mut max_edges = 0;
    let mut counts = [0u64; 3];
    for round in 0..ROUNDS {
        let started = Instant::now();
        let mut map = NavigationMap::build(&generator, &mut store, bounds)?;
        builds.push(started.elapsed());
        for pass in 0..3 {
            if pass == 2 {
                let shape = if round % 2 == 0 {
                    Shape::Floor
                } else {
                    Shape::Solid
                };
                store.set_tile(&generator, IVec3::new(1, 25, 15), tile(shape));
                let started = Instant::now();
                if !map.refresh(&generator, &mut store)? {
                    return Err("expected stale route fixture".into());
                }
                builds.push(started.elapsed());
            }
            for &(start, end) in &endpoints {
                let started = Instant::now();
                let path = map.find_path(start, end)?;
                samples.push(started.elapsed());
                if path.first() != Some(&start)
                    || path.last() != Some(&end)
                    || ChunkCoord::of(start) == ChunkCoord::of(end)
                    || !path.windows(2).all(|w| map.can_step(w[0], w[1]))
                {
                    return Err("invalid cross-level path".into());
                }
                let crossings: Vec<_> = path.windows(2).filter(|w| w[0].z != w[1].z).collect();
                let kind = (start.y / 2 % 3) as usize;
                let expected_delta = [IVec3::Z, IVec3::X + IVec3::Z, IVec3::X - 2 * IVec3::Z][kind];
                if crossings.len() != 1 || crossings[0][1] - crossings[0][0] != expected_delta {
                    return Err("route bypassed the authored transition".into());
                }
                counts[kind] += 1;
                min_edges = min_edges.min(path.len() - 1);
                max_edges = max_edges.max(path.len() - 1);
            }
        }
    }
    samples.sort_unstable();
    builds.sort_unstable();
    let percentile = |s: &[Duration], p: usize| s[(s.len() * p).div_ceil(100) - 1];
    let p99 = percentile(&samples, 99);
    let mut result = PerfResult::measured("path-cross-level", 0, p99);
    let n = samples.len() as u64;
    for (key, value) in [
        ("samples", n),
        ("cross_chunk", n),
        ("cold", n / 3),
        ("warm", n / 3),
        ("rebuilt", n / 3),
        ("ramp", counts[1]),
        ("stairs", counts[0]),
        ("drop", counts[2]),
        ("min_edges", min_edges as u64),
        ("max_edges", max_edges as u64),
        ("query_p50_ns", percentile(&samples, 50).as_nanos() as u64),
        ("query_p95_ns", percentile(&samples, 95).as_nanos() as u64),
        ("query_p99_ns", p99.as_nanos() as u64),
        ("domain_builds", builds.len() as u64),
        ("domain_p99_ns", percentile(&builds, 99).as_nanos() as u64),
        ("seed", seed),
    ] {
        result.details.insert(key.into(), value);
    }
    Ok(result)
}
