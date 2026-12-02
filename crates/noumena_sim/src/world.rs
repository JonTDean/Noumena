//! The world in the simulation: the generator, the chunk store and its lifecycle, and the world's
//! share of the state hash. Liquids and later systems run in [`WorldSet::Liquids`], before the
//! lifecycle pass in [`WorldSet::Lifecycle`].

pub(crate) mod loading;
pub mod modding;
pub use loading::{WorldReadError, record_read_error};

use std::collections::BTreeSet;

use bevy_app::{App, Plugin};
use bevy_ecs::prelude::*;
use noumena_core::{SimTick, StateHasher};
use noumena_world::{
    ChunkCoord, ChunkStore, LifecyclePolicy, MaterialRegistry, WorldConfig, WorldGen, active_set,
    world_hash,
};

use crate::{SimTickSchedule, StateHashAppExt};

/// Adds a world generated from `seed`: its material registry, generator, chunk store, view and
/// lifecycle policy.
///
/// # Panics
/// When building, if `config` is invalid; callers validate user input first.
pub struct WorldPlugin {
    pub seed: u64,
    pub config: WorldConfig,
}

/// The chunks players are looking at. The server fills it from clients' views; it only adds to the
/// active set and never decides on its own what is simulated.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewChunks(pub BTreeSet<ChunkCoord>);

/// Where world systems run within a tick, in this order.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorldSet {
    Plants,
    Animals,
    Liquids,
    Lifecycle,
}

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        let mut registry = MaterialRegistry::default();
        let world_gen = WorldGen::new(self.seed, self.config.clone(), &mut registry)
            .unwrap_or_else(|e| panic!("cannot create the world: {e}"));
        app.insert_resource(registry)
            .insert_resource(world_gen)
            .init_resource::<ChunkStore>()
            .init_resource::<ViewChunks>()
            .insert_resource(LifecyclePolicy::default())
            .configure_sets(
                SimTickSchedule,
                (
                    WorldSet::Plants,
                    WorldSet::Animals,
                    WorldSet::Liquids,
                    WorldSet::Lifecycle,
                )
                    .chain(),
            )
            .add_systems(
                SimTickSchedule,
                update_world_lifecycle.in_set(WorldSet::Lifecycle),
            )
            .add_state_hash_contributor("world", hash_world);
    }
}

fn update_world_lifecycle(
    world_gen: Res<WorldGen>,
    view: Res<ViewChunks>,
    policy: Res<LifecyclePolicy>,
    tick: Res<SimTick>,
    mut store: ResMut<ChunkStore>,
) {
    let active = active_set(&view.0, &store.unsettled(), &policy, &world_gen);
    store.update_lifecycle(&world_gen, &active, tick.get(), &policy);
}

fn hash_world(world: &mut World, hasher: &mut StateHasher) {
    let (world_gen, registry) = (
        world.resource::<WorldGen>(),
        world.resource::<MaterialRegistry>(),
    );
    hasher.write_u64(world_hash(
        world_gen,
        registry,
        world.resource::<ChunkStore>(),
    ));
}
