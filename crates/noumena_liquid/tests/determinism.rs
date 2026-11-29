mod common;

use std::collections::BTreeSet;

use bevy_math::IVec3;
use common::Sim;
use noumena_world::WorldConfig;

fn v(x: i32, y: i32, z: i32) -> IVec3 {
    IVec3::new(x, y, z)
}

/// The tunnel's floor level at `x`: one level lower every 6 tiles, from 55 at x 32 to 24 at x 223.
/// That is steeper than water's natural slope (one level per 7 tiles), so a flood keeps running.
fn tunnel_floor(x: i32) -> i32 {
    55 - (x - 32) / 6
}

/// A lake (x 20–30, levels 56–60) breached into a sealed cave that descends east through six chunks,
/// then 1,000 ticks. Returns the store's hash, the farthest x the water reached, and the number of
/// chunk columns (along x) it changed.
fn dam_break() -> (u64, i32, usize) {
    let config = WorldConfig {
        width: 256,
        depth: 256,
        levels: 64,
        surface_level: 20,
        sea_level: 20,
    };
    let mut sim = Sim::with(1, config);
    sim.basin(v(20, 100, 56), v(30, 110, 61));
    for z in 56..=60 {
        for y in 100..=110 {
            for x in 20..=30 {
                sim.water(v(x, y, z), 7);
            }
        }
    }
    for x in 31..=224 {
        let floor = tunnel_floor(x.clamp(32, 223));
        for y in 103..=107 {
            sim.solid(v(x, y, floor));
            sim.solid(v(x, y, floor + 3));
            let wall = x == 224 || y == 103 || y == 107;
            for z in [floor + 1, floor + 2] {
                if wall {
                    sim.solid(v(x, y, z))
                } else {
                    sim.open(v(x, y, z))
                }
            }
        }
    }
    let total = |sim: &mut Sim| sim.total(v(0, 96, 16), v(255, 127, 63));
    let before = total(&mut sim);
    sim.ticks(1000);
    assert_eq!(total(&mut sim), before, "a sealed system conserves water");
    let reach = (32..=223)
        .filter(|x| (1..=2).any(|dz| sim.depth(v(*x, 105, tunnel_floor(*x) + dz)) > 0))
        .max()
        .unwrap_or(0);
    let columns: BTreeSet<i32> = sim.store.modified().map(|(c, _)| c.0.x).collect();
    (sim.store.content_hash(), reach, columns.len())
}

#[test]
fn dam_break_across_chunks_is_deterministic() {
    let (first, reach, columns) = dam_break();
    assert!(
        reach >= 128,
        "the flood crossed three chunk borders, reaching x {reach}"
    );
    assert!(
        columns >= 7,
        "building and flooding the cave changed seven chunk columns: {columns}"
    );
    assert_eq!(dam_break().0, first);
}

#[test]
fn transfers_never_chain_within_a_tick() {
    let mut sim = Sim::new();
    sim.basin(v(40, 40, 22), v(40, 40, 25));
    sim.water(v(40, 40, 25), 1);
    for expected in [24, 23, 22, 22] {
        sim.tick();
        let column: Vec<u8> = (22..=25).map(|z| sim.depth(v(40, 40, z))).collect();
        let mut want = vec![0; 4];
        want[(expected - 22) as usize] = 1;
        assert_eq!(column, want, "the unit moves one level per tick");
    }
}
