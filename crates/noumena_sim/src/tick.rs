//! The tick schedule and the driver that decides how many ticks run each update.

use bevy_app::AppExit;
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ScheduleLabel;
use bevy_time::Time;
use noumena_core::SimTick;

/// The schedule that holds every simulation system. It runs once per tick.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SimTickSchedule;

/// How fast ticks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickPacing {
    /// One tick per app update, as fast as the caller updates. Used for tests, smoke runs
    /// and benchmarks.
    Unlimited,
    /// Ticks follow elapsed virtual time at this rate.
    Fixed { ticks_per_second: u32 },
}

/// The most ticks one update may run. Any backlog beyond this is dropped, so a slow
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
}

impl SimDriver {
    pub(crate) fn new(pacing: TickPacing, max_ticks: Option<u64>) -> Self {
        Self {
            pacing,
            max_ticks,
            accumulated: 0,
            finished: false,
        }
    }

    /// How many ticks are due this update, given the elapsed time.
    fn due(&mut self, elapsed_nanos: u128) -> u32 {
        match self.pacing {
            TickPacing::Unlimited => 1,
            TickPacing::Fixed { ticks_per_second } => {
                self.accumulated += elapsed_nanos * u128::from(ticks_per_second);
                let due = self.accumulated / NANOS_PER_SECOND;
                self.accumulated %= NANOS_PER_SECOND;
                u32::try_from(due)
                    .unwrap_or(u32::MAX)
                    .min(MAX_CATCHUP_TICKS)
            }
        }
    }
}

/// Runs `SimTickSchedule` once, then advances `SimTick`.
pub fn run_tick(world: &mut World) {
    world.run_schedule(SimTickSchedule);
    let mut tick = world.resource_mut::<SimTick>();
    *tick = tick.next();
}

/// Runs the ticks due this update and requests exit once `max_ticks` is reached.
pub(crate) fn drive_sim(world: &mut World) {
    let elapsed = world.resource::<Time>().delta().as_nanos();
    let due = {
        let mut driver = world.resource_mut::<SimDriver>();
        if driver.finished {
            return;
        }
        driver.due(elapsed)
    };
    for _ in 0..due {
        if reached_max(world) {
            break;
        }
        run_tick(world);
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
