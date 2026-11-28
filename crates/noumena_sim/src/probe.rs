//! A scaffolding fixture that exercises the determinism plumbing (random streams, stable
//! ordering and state hashing) before real simulation systems exist. Removed in v0.1.

use bevy_app::{App, Plugin, Startup};
use bevy_ecs::prelude::*;
use noumena_core::{RngStreams, SimRng, StateHash, StateHasher};
use rand_core::Rng;

use crate::{SimTickSchedule, StateHashAppExt};

/// The random stream the probes draw from.
pub const PROBE_STREAM: &str = "probe";

/// Spawns `count` probes whose values change every tick.
pub struct ProbePlugin {
    pub count: u32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probe {
    pub id: u32,
    pub value: u64,
}

#[derive(Resource)]
struct ProbeRng(SimRng);

impl Plugin for ProbePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ProbeCount(self.count))
            .add_systems(Startup, spawn_probes)
            .add_systems(SimTickSchedule, advance_probes)
            .add_state_hash_contributor("probe", hash_probes);
    }
}

#[derive(Resource)]
struct ProbeCount(u32);

/// Runs on the first update, after every plugin is built, so `SimPlugin`'s random streams
/// exist whatever order the plugins were added in.
fn spawn_probes(mut commands: Commands, streams: Res<RngStreams>, count: Res<ProbeCount>) {
    commands.insert_resource(ProbeRng(streams.stream(PROBE_STREAM)));
    for id in 0..count.0 {
        commands.spawn(Probe { id, value: 0 });
    }
}

fn advance_probes(mut rng: ResMut<ProbeRng>, mut probes: Query<&mut Probe>) {
    let mut sorted: Vec<Mut<Probe>> = probes.iter_mut().collect();
    sorted.sort_by_key(|p| p.id);
    for mut probe in sorted {
        probe.value = probe.value.rotate_left(5) ^ rng.0.next_u64();
    }
}

fn hash_probes(world: &mut World, hasher: &mut StateHasher) {
    let mut query = world.query::<&Probe>();
    let mut probes: Vec<(u32, u64)> = query.iter(world).map(|p| (p.id, p.value)).collect();
    probes.sort_unstable();
    for (id, value) in probes {
        id.hash_state(hasher);
        value.hash_state(hasher);
    }
}
