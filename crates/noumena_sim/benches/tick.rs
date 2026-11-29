//! Micro-benchmark: one simulation tick of an empty (unvisited) world.

use bevy_app::App;
use criterion::{Criterion, criterion_group, criterion_main};
use noumena_sim::{SimPlugin, TickPacing, WorldPlugin, run_tick};
use noumena_world::WorldConfig;

fn run_tick_empty_world(c: &mut Criterion) {
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed: 42,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 42,
            config: WorldConfig::default(),
        },
    ));
    app.update();
    c.bench_function("run_tick_empty_world", |b| {
        b.iter(|| run_tick(app.world_mut()))
    });
}

criterion_group!(benches, run_tick_empty_world);
criterion_main!(benches);
