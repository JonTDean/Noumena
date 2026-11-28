use bevy_app::App;
use noumena_core::SimTick;
use noumena_sim::{ProbePlugin, SimPlugin, TickPacing, world_state_hash};

fn run(seed: u64, ticks: u64) -> (SimTick, u64) {
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed,
            pacing: TickPacing::Unlimited,
            max_ticks: Some(ticks),
        },
        ProbePlugin { count: 16 },
    ));
    let mut updates = 0;
    while app.should_exit().is_none() {
        app.update();
        updates += 1;
        assert!(updates <= ticks + 10, "simulation did not stop");
    }
    let tick = *app.world().resource::<SimTick>();
    (tick, world_state_hash(app.world_mut()))
}

#[test]
fn same_seed_same_hash_after_600_ticks() {
    assert_eq!(run(42, 600), run(42, 600));
}

#[test]
fn different_seed_different_hash() {
    assert_ne!(run(42, 600).1, run(43, 600).1);
}

#[test]
fn stops_exactly_at_max_ticks() {
    assert_eq!(run(42, 600).0, SimTick(600));
}

#[test]
fn zero_max_ticks_exits_without_ticking() {
    assert_eq!(run(42, 0).0, SimTick(0));
}

#[test]
fn hash_changes_every_tick() {
    assert_ne!(run(42, 10).1, run(42, 11).1);
}
