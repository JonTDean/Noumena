//! Noumena's headless simulation: a fixed-tick schedule that runs independently of the
//! frame rate, tick pacing, and the world state hash used to compare runs.
//!
//! This crate depends only on non-rendering Bevy crates, so the dedicated server and the
//! client run exactly the same simulation.

pub mod ecology;
mod hash;
mod tick;
pub mod world;

use bevy_app::{App, Plugin, Update};
use bevy_ecs::schedule::{IntoScheduleConfigs, LogLevel, ScheduleBuildSettings};
use noumena_core::{RngStreams, SimSeed, SimTick};

pub use hash::{StateHashAppExt, StateHashRegistry, world_state_hash};
pub use tick::{
    CLOCK_EXHAUSTED, ClockExhausted, MAX_CATCHUP_TICKS, SimSpeed, SimTickSchedule, SimUpdateSet,
    TickPacing, reset_clock, run_tick, simulation_error,
};
pub use world::modding::{
    EngineAdapter, MAX_MOD_DIAGNOSTICS, ModDiagnostics, ModPlugin, ModProbe, ModRuntime, ModSet,
    ModStorage, ModWatchdog, ModWork, PathCache, PathCaps, SpatialCaps, base_packages,
    install_mods, mods_halted,
};
pub use world::{ViewChunks, WorldPlugin, WorldReadError, WorldSet, record_read_error};

/// Adds the simulation: seed, tick counter, random streams, speed (1×), the tick schedule (with
/// ambiguity detection set to error) and the driver that runs ticks from `Update`.
pub struct SimPlugin {
    pub seed: u64,
    pub pacing: TickPacing,
    /// Stop after this many ticks and request `AppExit::Success`. `Some(0)` exits on the
    /// first update without ticking.
    pub max_ticks: Option<u64>,
}

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        let seed = SimSeed(self.seed);
        app.insert_resource(seed)
            .insert_resource(SimTick::default())
            .insert_resource(RngStreams::new(seed))
            .init_resource::<SimSpeed>()
            .init_resource::<StateHashRegistry>()
            .insert_resource(tick::SimDriver::new(self.pacing, self.max_ticks))
            .init_schedule(SimTickSchedule)
            .edit_schedule(SimTickSchedule, |schedule| {
                // The ordered world stages share large working sets. Keep them on the driver
                // thread even when the graphical client enables Bevy's multithreaded executor.
                schedule.set_executor(bevy_ecs::schedule::SingleThreadedExecutor::new());
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..Default::default()
                });
            })
            .add_systems(Update, tick::drive_sim.in_set(SimUpdateSet));
    }
}
