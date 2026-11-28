//! Deterministic hashing of simulation state, used to compare runs.

use xxhash_rust::xxh3::Xxh3;

/// A streaming xxh3-64 hasher with seed 0. Its output is stable across runs, builds and
/// platforms, unlike `std`'s hashers.
pub struct StateHasher(Xxh3);

impl StateHasher {
    #[must_use]
    pub fn new() -> Self {
        Self(Xxh3::new())
    }

    pub fn write_u64(&mut self, value: u64) {
        self.0.update(&value.to_le_bytes());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    #[must_use]
    pub fn finish(&self) -> u64 {
        self.0.digest()
    }
}

impl Default for StateHasher {
    fn default() -> Self {
        Self::new()
    }
}

/// State that contributes to a world's state hash.
pub trait StateHash {
    fn hash_state(&self, hasher: &mut StateHasher);
}

impl StateHash for u64 {
    fn hash_state(&self, hasher: &mut StateHasher) {
        hasher.write_u64(*self);
    }
}

impl StateHash for u32 {
    fn hash_state(&self, hasher: &mut StateHasher) {
        hasher.write_u64(u64::from(*self));
    }
}

impl StateHash for crate::SimTick {
    fn hash_state(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.0);
    }
}
