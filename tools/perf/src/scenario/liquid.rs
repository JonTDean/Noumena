//! A sealed lake draining through a descending six-chunk tunnel, using integrated tick systems.
use super::{PerfResult, Scenario, ScenarioError};
use bevy_ecs::prelude::Mut;
use bevy_math::IVec3;
use noumena_server::{ServerConfig, build_server_app};
use noumena_sim::TickPacing;
use noumena_world::{ChunkStore, LiquidKind, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen};
use std::time::Instant;

fn floor(x: i32) -> i32 {
    55 - (x.clamp(32, 223) - 32) / 6
}

fn build_basin(store: &mut ChunkStore, generator: &WorldGen, registry: &MaterialRegistry) {
    let solid = Tile::new(
        registry.index_of("noumena.base:granite").unwrap(),
        Shape::Solid,
    );
    let open = Tile::new(registry.index_of("noumena.base:air").unwrap(), Shape::Open);
    for y in 99..=111 {
        for x in 19..=31 {
            store.set_tile(generator, IVec3::new(x, y, 55), solid);
            for z in 56..=61 {
                let edge = x == 19 || x == 31 || y == 99 || y == 111;
                let tile = if edge {
                    solid
                } else if z <= 60 {
                    open.with_liquid(LiquidKind::Water, 7)
                } else {
                    open
                };
                store.set_tile(generator, IVec3::new(x, y, z), tile);
            }
        }
    }
    for x in 31..=224 {
        let z = floor(x);
        for y in 103..=107 {
            store.set_tile(generator, IVec3::new(x, y, z), solid);
            store.set_tile(generator, IVec3::new(x, y, z + 3), solid);
            for dz in 1..=2 {
                let tile = if x == 224 || y == 103 || y == 107 {
                    solid
                } else {
                    open
                };
                store.set_tile(generator, IVec3::new(x, y, z + dz), tile);
            }
        }
    }
}

pub(super) fn run(scenario: &Scenario, seed: u64) -> Result<PerfResult, ScenarioError> {
    let config = ServerConfig {
        seed,
        pacing: TickPacing::Unlimited,
        max_ticks: Some(scenario.ticks),
        world: WorldConfig {
            width: 256,
            depth: 256,
            levels: 64,
            surface_level: 20,
            sea_level: 20,
        },
        ..ServerConfig::default()
    };
    let mut app = build_server_app(&config);
    app.world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            build_basin(
                &mut store,
                world.resource::<WorldGen>(),
                world.resource::<MaterialRegistry>(),
            );
        });
    app.finish();
    app.cleanup();
    let mut peak = app.world().resource::<ChunkStore>().memory_bytes();
    let started = Instant::now();
    for _ in 0..scenario.ticks {
        app.update();
        peak = peak.max(app.world().resource::<ChunkStore>().memory_bytes());
    }
    let elapsed = started.elapsed();
    let reach = app
        .world_mut()
        .resource_scope(|world, mut store: Mut<ChunkStore>| {
            let generator = world.resource::<WorldGen>();
            (32..=223)
                .filter(|x| {
                    (1..=2).any(|dz| {
                        store
                            .tile(generator, IVec3::new(*x, 105, floor(*x) + dz))
                            .liquid_depth()
                            > 0
                    })
                })
                .max()
                .unwrap_or(0)
        });
    if scenario.ticks >= 1800 && reach != 223 {
        return Err(format!("dam flood reached only x={reach}").into());
    }
    let final_tick = app.world().resource::<noumena_core::SimTick>().get();
    if final_tick != scenario.ticks {
        return Err(format!("flood ran {final_tick} ticks, expected {}", scenario.ticks).into());
    }
    let mut result = PerfResult::measured(scenario.name, scenario.ticks, elapsed);
    result.memory_bytes = Some(peak as u64);
    result.details.insert("water_reach_x".into(), reach as u64);
    result.details.insert("final_tick".into(), final_tick);
    Ok(result)
}
