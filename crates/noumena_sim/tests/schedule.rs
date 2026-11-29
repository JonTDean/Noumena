use std::time::Duration;

use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use noumena_core::SimTick;
use noumena_sim::{MAX_CATCHUP_TICKS, SimPlugin, SimTickSchedule, TickPacing, run_tick};

#[derive(Resource, Default)]
struct Counter(u32);

fn bump_a(mut c: ResMut<Counter>) {
    c.0 += 1;
}

fn bump_b(mut c: ResMut<Counter>) {
    c.0 += 2;
}

fn paced_app(step: Duration) -> App {
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .add_plugins(SimPlugin {
            seed: 1,
            pacing: TickPacing::Fixed {
                ticks_per_second: 60,
            },
            max_ticks: None,
        });
    app
}

fn tick_of(app: &App) -> u64 {
    app.world().resource::<SimTick>().get()
}

#[test]
#[should_panic(expected = "conflicting data access")]
fn ambiguous_sim_systems_panic_on_first_tick() {
    let mut app = App::new();
    app.add_plugins(SimPlugin {
        seed: 1,
        pacing: TickPacing::Unlimited,
        max_ticks: None,
    })
    .init_resource::<Counter>()
    .add_systems(SimTickSchedule, (bump_a, bump_b));
    run_tick(app.world_mut());
}

#[test]
fn fixed_pacing_follows_elapsed_time() {
    let mut app = paced_app(Duration::from_millis(100));
    app.update();
    let after_first = tick_of(&app);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(after_first, 0, "the first update has zero elapsed time");
    assert_eq!(tick_of(&app), 60);
}

#[test]
fn fixed_pacing_caps_catch_up() {
    let mut app = paced_app(Duration::from_secs(1));
    app.update();
    let before = tick_of(&app);
    app.update();
    assert_eq!(tick_of(&app) - before, u64::from(MAX_CATCHUP_TICKS));
    app.update();
    assert_eq!(tick_of(&app) - before, 2 * u64::from(MAX_CATCHUP_TICKS));
}

#[test]
fn ordered_tick_work_runs_on_the_driver_thread() {
    let mut app = paced_app(Duration::ZERO);
    let driver = std::thread::current().id();
    app.init_resource::<Counter>()
        .add_systems(SimTickSchedule, move |mut c: ResMut<Counter>| {
            assert_eq!(std::thread::current().id(), driver);
            c.0 += 1;
        });
    for _ in 0..4 {
        assert!(run_tick(app.world_mut()));
    }
    assert_eq!(app.world().resource::<Counter>().0, 4);
}
