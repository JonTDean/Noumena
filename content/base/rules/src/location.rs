use crate::profile::GrassProfile;
use noumena_mod_sdk::{Chunk, Coord, EntityId};
use xxhash_rust::xxh3::xxh3_64;

/// Tile coordinates map to 32 x 32 x 16 chunks in the public terrain format.
pub fn chunk(p: Coord) -> Chunk {
    Chunk {
        x: p.x.div_euclid(32),
        y: p.y.div_euclid(32),
        z: p.z.div_euclid(16),
    }
}

fn rank(label: &[u8], seed: u64, point: [i32; 3]) -> u64 {
    // The two domain tags fit beside the seed and three coordinates in a single short input.
    let mut input = [0; b"grazer-wander".len() + 8 + 12];
    let mut end = label.len();
    input[..end].copy_from_slice(label);
    input[end..end + 8].copy_from_slice(&seed.to_le_bytes());
    end += 8;
    for axis in point {
        input[end..end + 4].copy_from_slice(&axis.to_le_bytes());
        end += 4;
    }
    xxh3_64(&input[..end])
}

/// The v0.2 wandering direction roll, keyed by the public world seed, entity, tile and tick.
pub fn wander(seed: u64, id: EntityId, p: Coord, tick: u64) -> u64 {
    rank(b"grazer-wander", seed ^ id.get(), [p.x, p.y, p.z]) ^ tick.rotate_left(17)
}

impl GrassProfile {
    /// First chunk-phased update after the completed tick, saturating on the final tick.
    pub fn deadline(&self, p: Coord, seed: u64, tick: u64) -> u64 {
        let c = chunk(p);
        let period = u64::from(self.plant_interval.get());
        let phase = rank(b"plant-batch", seed, [c.x, c.y, c.z]) % period;
        tick.saturating_add(1 + (phase + period - tick % period) % period)
    }
}
