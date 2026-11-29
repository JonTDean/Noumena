//! The world state hash: the tick plus every registered contributor, in order.

pub(crate) mod life;
use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_core::{SimTick, StateHash, StateHasher};

/// Writes one part of the world's state into the hasher. It must visit state in a stable
/// order (for example sorted by id), never in query or hash-map order.
pub type StateHashContributor = fn(&mut World, &mut StateHasher);

/// The registered contributors, in the order they were added.
#[derive(Resource, Default)]
pub struct StateHashRegistry {
    contributors: Vec<(&'static str, StateHashContributor)>,
}

pub trait StateHashAppExt {
    /// Registers a contributor to the world state hash under a stable name.
    fn add_state_hash_contributor(
        &mut self,
        name: &'static str,
        f: StateHashContributor,
    ) -> &mut Self;
}

impl StateHashAppExt for App {
    fn add_state_hash_contributor(
        &mut self,
        name: &'static str,
        f: StateHashContributor,
    ) -> &mut Self {
        let world = self.world_mut();
        world
            .get_resource_or_init::<StateHashRegistry>()
            .contributors
            .push((name, f));
        self
    }
}

/// Hashes the current tick and every registered contributor.
pub fn world_state_hash(world: &mut World) -> u64 {
    let contributors = world
        .get_resource::<StateHashRegistry>()
        .map(|r| r.contributors.clone())
        .unwrap_or_default();
    let mut hasher = StateHasher::new();
    world.resource::<SimTick>().hash_state(&mut hasher);
    for (name, contribute) in contributors {
        hasher.write_bytes(name.as_bytes());
        contribute(world, &mut hasher);
    }
    hasher.finish()
}
