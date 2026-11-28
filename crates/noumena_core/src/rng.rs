//! Deterministic random streams, one per labelled consumer.

use bevy_ecs::prelude::Resource;
use rand_core::SeedableRng;
use xxhash_rust::xxh3::xxh3_64;

/// The random generator every simulation system uses.
pub type SimRng = rand_chacha::ChaCha8Rng;

/// Hands out independent random streams derived from the world seed.
///
/// Each stream is ChaCha8 seeded from the world seed, with its stream id set to the xxh3
/// hash of the label. The same seed and label always give the same sequence, and
/// different labels give independent sequences.
#[derive(Resource, Clone, Debug)]
pub struct RngStreams {
    seed: u64,
}

impl RngStreams {
    #[must_use]
    pub fn new(seed: crate::SimSeed) -> Self {
        Self { seed: seed.0 }
    }

    /// The stream for `label`, starting from its beginning.
    #[must_use]
    pub fn stream(&self, label: &str) -> SimRng {
        let mut rng = SimRng::seed_from_u64(self.seed);
        rng.set_stream(xxh3_64(label.as_bytes()));
        rng
    }
}
