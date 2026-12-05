//! Deterministic ecology of bounded surface habitats.
mod animals;
mod config;
pub(crate) use animals::tiers;
pub use config::{BaseSpecies, EcologyConfig, MEADOW_GRASS, MEADOW_GRAZER};
pub use tiers::RequestedView;
pub use tiers::terrain::{AnimalNavigation, due_navigation};
pub mod persistence;
mod plants;
pub use animals::{Animal, AnimalActivity};
mod seed;
mod state;

pub use seed::{Habitat, SeedPlan, animals::seed_animals, profiles::seed_session};
pub use state::{EcologyState, LifeId, Plant};

use bevy_app::{App, Plugin};
use bevy_ecs::prelude::*;
use noumena_core::StateHasher;
use noumena_world::{ChunkStore, MaterialRegistry, WorldGen};

use crate::StateHashAppExt;

/// Installs empty authoritative state. New world creation explicitly calls seed_habitat.
pub struct EcologyPlugin;

impl Plugin for EcologyPlugin {
    fn build(&self, app: &mut App) {
        crate::ModPlugin.build(app);
        app.init_resource::<EcologyConfig>()
            .init_resource::<EcologyState>()
            .init_resource::<RequestedView>()
            .init_resource::<AnimalNavigation>()
            .add_systems(
                crate::SimTickSchedule,
                plants::update_plants
                    .in_set(crate::WorldSet::Plants)
                    .run_if(not(resource_exists::<crate::ModRuntime>)),
            )
            .add_systems(
                crate::SimTickSchedule,
                animals::schedule::update
                    .in_set(crate::WorldSet::Animals)
                    .run_if(not(resource_exists::<crate::ModRuntime>)),
            )
            .add_state_hash_contributor("ecology", hash_ecology);
    }
}

/// Version of the ecology hash domain: 2 hashes full `u32` species references.
const ECOLOGY_HASH_VERSION: u64 = 2;

fn hash_ecology(world: &mut World, hash: &mut StateHasher) {
    hash.write_u64(ECOLOGY_HASH_VERSION);
    world.resource::<RequestedView>().write_hash(hash);
    world.resource::<EcologyConfig>().write_hash(hash);
    world.resource::<EcologyState>().write_hash(hash);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeedReport {
    pub requested: u32,
    pub placed: u32,
}

impl SeedReport {
    pub fn shortfall(self) -> u32 {
        self.requested - self.placed
    }
}

/// Seeds one fresh world atomically. Invalid configuration, repeated seeding, exhausted IDs or
/// unreadable terrain leave all ecology and timing untouched. An unsuitable habitat succeeds empty.
pub fn seed_habitat(
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
    config: &EcologyConfig,
    state: &mut EcologyState,
    t: u64,
) -> Result<SeedReport, String> {
    seed_profiled_plants(
        generator,
        store,
        registry,
        config,
        state,
        t,
        &seed::profiles::grass(config),
    )
}

fn seed_profiled_plants(
    generator: &WorldGen,
    store: &mut ChunkStore,
    registry: &MaterialRegistry,
    config: &EcologyConfig,
    state: &mut EcologyState,
    t: u64,
    profile: &noumena_base_rules::profile::GrassProfile,
) -> Result<SeedReport, String> {
    if state.habitat().is_some() || state.last_id() != 0 {
        return Err("habitat already established".into());
    }
    let plan = SeedPlan::new(generator, config.habitat_side)?;
    let sites = plan
        .sites(
            store,
            registry,
            config.initial_plants,
            config.plants_per_chunk,
        )
        .map_err(|e| e.to_string())?;
    let placed = sites.len() as u32;
    state.establish(plan.habitat, &sites, generator.seed, profile, t)?;
    Ok(SeedReport {
        requested: config.initial_plants,
        placed,
    })
}
