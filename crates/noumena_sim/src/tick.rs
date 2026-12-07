//! The tick schedule and the driver that decides how many ticks run each update.

use bevy_app::AppExit;
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ScheduleLabel;
use bevy_time::Time;
use noumena_core::{RngStreams, SimSeed, SimTick};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// The schedule that holds every simulation system. It runs once per tick.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimTickSchedule;

/// The Update system that advances the simulation.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SimUpdateSet;

/// How fast ticks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickPacing {
    /// One tick per app update, as fast as the caller updates. Used for tests, smoke runs
    /// and benchmarks.
    Unlimited,
    /// Ticks follow elapsed virtual time at this rate.
    Fixed { ticks_per_second: u32 },
}

/// How fast the simulation runs relative to its tick rate. Speed changes only how many ticks run per
/// second, never what a tick does.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SimSpeed {
    Paused,
    #[default]
    X1,
    X2,
    X3,
}

impl SimSpeed {
    /// 0 when paused, otherwise 1, 2 or 3.
    #[must_use]
    pub fn multiplier(self) -> u32 {
        match self {
            SimSpeed::Paused => 0,
            SimSpeed::X1 => 1,
            SimSpeed::X2 => 2,
            SimSpeed::X3 => 3,
        }
    }

    /// The speed's byte in saves and messages: its multiplier.
    #[must_use]
    pub fn as_u8(self) -> u8 {
        self.multiplier() as u8
    }

    #[must_use]
    pub fn from_u8(value: u8) -> Option<SimSpeed> {
        [SimSpeed::Paused, SimSpeed::X1, SimSpeed::X2, SimSpeed::X3]
            .get(usize::from(value))
            .copied()
    }
}

impl std::str::FromStr for SimSpeed {
    type Err = String;

    /// Parses `paused`, `1`, `2` or `3`.
    fn from_str(s: &str) -> Result<SimSpeed, String> {
        match s {
            "paused" => Ok(SimSpeed::Paused),
            "1" => Ok(SimSpeed::X1),
            "2" => Ok(SimSpeed::X2),
            "3" => Ok(SimSpeed::X3),
            _ => Err(format!("speed must be paused, 1, 2 or 3, not {s:?}")),
        }
    }
}

/// The most ticks one update may run at 1×. Any backlog beyond this is dropped, so a slow
/// machine falls behind real time instead of spiralling.
pub const MAX_CATCHUP_TICKS: u32 = 8;

const NANOS_PER_SECOND: u128 = 1_000_000_000;

#[derive(Resource)]
pub(crate) struct SimDriver {
    pacing: TickPacing,
    max_ticks: Option<u64>,
    /// Elapsed nanoseconds multiplied by the tick rate, so tick counts are exact integers.
    accumulated: u128,
    finished: bool,
    /// Counts clock resets, so state bound to one clock can tell it has been replaced.
    epoch: u64,
}

impl SimDriver {
    pub(crate) fn new(pacing: TickPacing, max_ticks: Option<u64>) -> Self {
        Self {
            pacing,
            max_ticks,
            accumulated: 0,
            finished: false,
            epoch: 0,
        }
    }

    pub(crate) fn epoch(&self) -> u64 {
        self.epoch
    }

    /// How many ticks are due this update, given the elapsed time and speed. A pause accrues no
    /// ticks, so resuming never bursts.
    fn due(&mut self, elapsed_nanos: u128, speed: SimSpeed) -> u32 {
        let multiplier = speed.multiplier();
        if multiplier == 0 {
            return 0;
        }
        match self.pacing {
            TickPacing::Unlimited => 1,
            TickPacing::Fixed { ticks_per_second } => {
                let rate = u128::from(ticks_per_second) * u128::from(multiplier);
                self.accumulated += elapsed_nanos * rate;
                let due = self.accumulated / NANOS_PER_SECOND;
                self.accumulated %= NANOS_PER_SECOND;
                u32::try_from(due)
                    .unwrap_or(u32::MAX)
                    .min(MAX_CATCHUP_TICKS * multiplier)
            }
        }
    }
}

/// Attempting to advance the terminal tick pauses pacing until world replacement.
#[derive(Resource)]
pub struct ClockExhausted;
pub const CLOCK_EXHAUSTED: &str = "simulation clock exhausted";

/// The current reason that simulation cannot advance, including mods halting it.
pub fn simulation_error(world: &World) -> Option<Cow<'_, str>> {
    if let Some(error) = world.get_resource::<crate::WorldReadError>() {
        Some(Cow::Borrowed(&error.0))
    } else if world.contains_resource::<ClockExhausted>() {
        Some(Cow::Borrowed(CLOCK_EXHAUSTED))
    } else {
        crate::world::modding::mods_halted(world).map(Cow::Owned)
    }
}

/// Replaces the simulation clock and random streams while keeping the server's pacing and exit limit.
pub fn reset_clock(world: &mut World, seed: u64, tick: u64, speed: SimSpeed) {
    let seed = SimSeed(seed);
    world.insert_resource(seed);
    world.insert_resource(RngStreams::new(seed));
    world.remove_resource::<ClockExhausted>();
    world.insert_resource(SimTick(tick));
    world.insert_resource(speed);
    let mut driver = world.resource_mut::<SimDriver>();
    driver.accumulated = 0;
    driver.finished = false;
    driver.epoch = driver.epoch.wrapping_add(1);
}

/// Resolves required saved inputs, then runs and advances one tick. False means no tick ran.
/// Direct callers receive the same pre-mutation storage gate as the pacing driver.
pub fn run_tick(world: &mut World) -> bool {
    let Some(next) = world.resource::<SimTick>().checked_next() else {
        world.insert_resource(ClockExhausted);
        world.insert_resource(SimSpeed::Paused);
        return false;
    };
    if crate::world::modding::mods_halted(world).is_some() {
        world.insert_resource(SimSpeed::Paused);
        return false;
    }
    if let Err(error) = crate::world::loading::prepare_tick(world, next.get()) {
        crate::record_read_error(world, error);
        return false;
    }
    world.run_schedule(SimTickSchedule);
    world.insert_resource(next);
    true
}

/// Runs the ticks due this update and requests exit once `max_ticks` is reached.
pub(crate) fn drive_sim(world: &mut World) {
    let elapsed = world.resource::<Time>().delta().as_nanos();
    let speed = world
        .get_resource::<SimSpeed>()
        .copied()
        .unwrap_or_default();
    let due = {
        let mut driver = world.resource_mut::<SimDriver>();
        if driver.finished {
            return;
        }
        driver.due(elapsed, speed)
    };
    for _ in 0..due {
        if reached_max(world) {
            break;
        }
        if !run_tick(world) {
            break;
        }
    }
    if reached_max(world) {
        world.resource_mut::<SimDriver>().finished = true;
        world.write_message(AppExit::Success);
    }
}

fn reached_max(world: &World) -> bool {
    let max = world.resource::<SimDriver>().max_ticks;
    max.is_some_and(|max| world.resource::<SimTick>().get() >= max)
}
