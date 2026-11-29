mod common;

use common::{Sim, sum, v};

#[test]
fn water_falls_into_open_space_below() {
    let mut sim = Sim::new();
    sim.basin(v(40, 40, 22), v(40, 40, 28));
    sim.water(v(40, 40, 28), 5);
    sim.tick();
    assert_eq!((sim.depth(v(40, 40, 27)), sim.depth(v(40, 40, 28))), (5, 0));
    sim.ticks(5);
    assert_eq!(sim.depth(v(40, 40, 22)), 5);
    assert_eq!(sum(&mut sim, v(40, 40, 22), v(40, 40, 28)), 5);
    sim.water(v(40, 40, 23), 5);
    sim.tick();
    assert_eq!(
        (sim.depth(v(40, 40, 22)), sim.depth(v(40, 40, 23))),
        (7, 3),
        "fills, keeps the rest"
    );
}

#[test]
fn water_spreads_to_level_within_one() {
    let mut sim = Sim::new();
    sim.basin(v(60, 50, 22), v(80, 50, 23));
    sim.water(v(70, 50, 22), 7);
    sim.water(v(71, 50, 22), 7);
    sim.ticks(300);
    let depths: Vec<u8> = (60..=80).map(|x| sim.depth(v(x, 50, 22))).collect();
    assert!(
        depths.windows(2).all(|w| w[0].abs_diff(w[1]) <= 1),
        "{depths:?}"
    );
    assert_eq!(depths.iter().map(|d| u64::from(*d)).sum::<u64>(), 14);
    assert!(
        depths.iter().filter(|d| **d > 0).count() >= 8,
        "water spread out: {depths:?}"
    );
    assert!(
        *depths.iter().max().unwrap() <= 3,
        "the peak came down: {depths:?}"
    );
}

#[test]
fn water_conserved_in_closed_basin() {
    let mut sim = Sim::new();
    let (min, max) = (v(100, 100, 22), v(108, 108, 26));
    sim.basin(min, max);
    for y in min.y..=max.y {
        for x in min.x..=max.x {
            sim.water(v(x, y, 24), ((x * 3 + y * 5) % 8) as u8);
            sim.water(v(x, y, 25), ((x + y * 7) % 8) as u8);
        }
    }
    let before = sum(&mut sim, min, max);
    sim.ticks(500);
    assert_eq!(sum(&mut sim, min, max), before);
    assert_eq!(
        sim.total(min, max),
        sim.total(min, max),
        "total_water is a pure read"
    );
}

#[test]
fn symmetric_flood_stays_symmetric() {
    let mut sim = Sim::new();
    let (min, max) = (v(86, 86, 22), v(105, 105, 27));
    sim.basin(min, max);
    for z in 22..=27 {
        for (x, y) in [(95, 95), (96, 95), (95, 96), (96, 96)] {
            sim.water(v(x, y, z), 7);
        }
    }
    sim.ticks(200);
    for z in min.z..=max.z {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let d = sim.depth(v(x, y, z));
                assert_eq!(
                    d,
                    sim.depth(v(191 - x, y, z)),
                    "x mirror at ({x}, {y}, {z})"
                );
                assert_eq!(
                    d,
                    sim.depth(v(x, 191 - y, z)),
                    "y mirror at ({x}, {y}, {z})"
                );
                assert_eq!(
                    d,
                    sim.depth(v(y, x, z)),
                    "diagonal mirror at ({x}, {y}, {z})"
                );
            }
        }
    }
    assert_eq!(sum(&mut sim, min, max), 6 * 4 * 7);
    assert!(
        sim.depth(v(90, 95, 22)) > 0,
        "the flood spread five tiles out"
    );
}

#[test]
fn symmetric_small_puddles_remain_stalled() {
    for depth in [2, 3] {
        let mut sim = Sim::new();
        sim.basin(v(40, 40, 22), v(44, 44, 22));
        for y in 40..=44 {
            for x in 40..=44 {
                sim.open(v(x, y, 22));
            }
        }
        sim.water(v(42, 42, 22), depth);
        sim.ticks(64);
        assert_eq!(sim.depth(v(42, 42, 22)), depth);
        for neighbor in [v(41, 42, 22), v(43, 42, 22), v(42, 41, 22), v(42, 43, 22)] {
            assert_eq!(sim.depth(neighbor), 0, "symmetry retains the small puddle");
        }
        assert_eq!(
            sum(&mut sim, v(40, 40, 22), v(44, 44, 22)),
            u64::from(depth)
        );
    }
}

#[test]
fn one_unit_staircase_is_a_settled_flat_ground_configuration() {
    let mut sim = Sim::new();
    sim.basin(v(40, 40, 22), v(47, 40, 22));
    for x in 40..=47 {
        sim.water(v(x, 40, 22), (47 - x) as u8);
    }
    sim.ticks(64);
    let depths: Vec<u8> = (40..=47).map(|x| sim.depth(v(x, 40, 22))).collect();
    assert_eq!(depths, vec![7, 6, 5, 4, 3, 2, 1, 0]);
    assert_eq!(sum(&mut sim, v(40, 40, 22), v(47, 40, 22)), 28);
}
