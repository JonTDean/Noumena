//! Mods halt the simulation without latching anything: after the clock moves either way until
//! they are reinstalled, and on the engine's own watchdog fault, which no mod can fake.
use super::{
    disabled,
    fixtures::{SEED, TestMod, app, install},
    status, ticks,
};
use noumena_core::SimTick;
use noumena_mod_host::runtime::Diagnostic;
use noumena_mod_sdk::FaultCode;
use noumena_sim::{ModWatchdog, SimSpeed, WorldReadError, reset_clock, run_tick, simulation_error};

#[test]
fn ticks_wait_for_reinstalled_mods_after_the_clock_moves_either_way() {
    let rule = TestMod::default();
    let mut app = app(rule.clone());
    ticks(&mut app, 2);
    for tick in [1, 10] {
        reset_clock(app.world_mut(), SEED, tick, SimSpeed::X1);
        assert!(!run_tick(app.world_mut()), "tick {tick}");
        let error = simulation_error(app.world()).expect("halted").into_owned();
        assert!(error.contains("reinstall"), "{error}");
        assert!(
            !app.world().contains_resource::<WorldReadError>(),
            "nothing latched"
        );
        assert_eq!(app.world().resource::<SimTick>().get(), tick);
        install(&mut app, rule.clone());
        ticks(&mut app, 1);
        assert_eq!(rule.runs().last().map(|(at, _)| *at), Some(tick + 1));
    }
}

#[test]
fn a_watchdog_halts_every_tick_until_mods_are_reinstalled() {
    let rule = TestMod::default();
    let mut app = app(rule.clone());
    ticks(&mut app, 1);
    let fault = Diagnostic::new(
        "t.m",
        "t.m:graze",
        1,
        FaultCode::Watchdog,
        "epoch interrupt",
    );
    app.insert_resource(ModWatchdog(fault));
    app.insert_resource(SimSpeed::X3);
    app.update();
    assert!(!run_tick(app.world_mut()));
    assert_eq!(
        app.world().resource::<SimTick>().get(),
        1,
        "not even a catch-up tick"
    );
    assert_eq!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
    let error = simulation_error(app.world()).expect("halted").into_owned();
    assert!(error.contains("watchdog"), "{error}");
    install(&mut app, rule);
    ticks(&mut app, 1);
}

#[test]
fn a_mod_cannot_fake_a_watchdog_fault_to_pause_the_simulation() {
    let rule = TestMod {
        fail_run: Some(("t.m:graze", FaultCode::Watchdog)),
        ..TestMod::default()
    };
    let mut app = app(rule);
    ticks(&mut app, 2);
    assert_eq!(status(&app, "t.m:graze"), disabled(FaultCode::Protocol, 1));
    assert!(!app.world().contains_resource::<ModWatchdog>());
    assert_ne!(*app.world().resource::<SimSpeed>(), SimSpeed::Paused);
}
