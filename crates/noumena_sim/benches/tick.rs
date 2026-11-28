//! Micro-benchmark: one simulation tick with 16 determinism probes.

use bevy_app::App;
use criterion::{Criterion, criterion_group, criterion_main};
use noumena_sim::{ProbePlugin, SimPlugin, TickPacing, run_tick};

fn run_tick_16_probes(c: &mut Criterion) {
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed: 42,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        ProbePlugin { count: 16 },
    ));
    app.update();
    c.bench_function("run_tick_16_probes", |b| {
        b.iter(|| run_tick(app.world_mut()))
    });
}

criterion_group!(benches, run_tick_16_probes);
criterion_main!(benches);
