use std::time::Duration;

use bevy_app::App;
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use noumena_core::SimTick;
use noumena_sim::{SimPlugin, SimSpeed, TickPacing};

fn paced(pacing: TickPacing, speed: SimSpeed) -> App {
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .add_plugins(SimPlugin {
            seed: 1,
            pacing,
            max_ticks: None,
        })
        .insert_resource(speed);
    app.update();
    app
}

const FIXED_60: TickPacing = TickPacing::Fixed {
    ticks_per_second: 60,
};

/// Ticks run by one more update.
fn step(app: &mut App) -> u64 {
    let before = app.world().resource::<SimTick>().get();
    app.update();
    app.world().resource::<SimTick>().get() - before
}

#[test]
fn x2_runs_twice_the_ticks() {
    for (speed, per_update) in [(SimSpeed::X1, 6), (SimSpeed::X2, 12), (SimSpeed::X3, 18)] {
        let mut app = paced(FIXED_60, speed);
        for _ in 0..5 {
            assert_eq!(step(&mut app), per_update, "{speed:?}");
        }
    }
}

#[test]
fn paused_runs_no_ticks() {
    let mut app = paced(FIXED_60, SimSpeed::Paused);
    for _ in 0..10 {
        assert_eq!(step(&mut app), 0);
    }
    app.insert_resource(SimSpeed::X1);
    assert_eq!(step(&mut app), 6, "a pause owes no ticks when it ends");
    let mut unlimited = paced(TickPacing::Unlimited, SimSpeed::Paused);
    assert_eq!(step(&mut unlimited), 0, "pause stops unlimited pacing too");
    unlimited.insert_resource(SimSpeed::X3);
    assert_eq!(
        step(&mut unlimited),
        1,
        "unlimited pacing runs one tick per update at any speed"
    );
}

#[test]
fn speed_defaults_to_x1_and_maps_to_u8() {
    let app = paced(FIXED_60, SimSpeed::default());
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::X1);
    let speeds = [SimSpeed::Paused, SimSpeed::X1, SimSpeed::X2, SimSpeed::X3];
    for (n, speed) in speeds.into_iter().enumerate() {
        assert_eq!(speed.multiplier(), n as u32);
        assert_eq!(SimSpeed::from_u8(speed.as_u8()), Some(speed));
    }
    assert_eq!(SimSpeed::from_u8(4), None);
    let parsed: Vec<_> = ["paused", "1", "2", "3"]
        .map(str::parse::<SimSpeed>)
        .into_iter()
        .collect();
    assert_eq!(parsed, speeds.map(Ok).to_vec());
    assert!("4".parse::<SimSpeed>().is_err() && "fast".parse::<SimSpeed>().is_err());
}
