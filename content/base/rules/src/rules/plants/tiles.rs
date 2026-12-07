//! A set of terrain coordinates. Each inhabited 32×32×16 chunk has one bit per tile.
use crate::chunk;
use noumena_mod_sdk::{Chunk, Coord};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Tiles(BTreeMap<Chunk, Box<[u64; 256]>>);
fn bit(p: Coord) -> (usize, u64) {
    let index = (p.x.rem_euclid(32) + 32 * p.y.rem_euclid(32) + 1024 * p.z.rem_euclid(16)) as usize;
    (index / 64, 1 << (index % 64))
}
impl Tiles {
    pub fn insert(&mut self, p: Coord) -> bool {
        let bits = self.0.entry(chunk(p)).or_insert_with(|| Box::new([0; 256]));
        let (word, mask) = bit(p);
        let fresh = bits[word] & mask == 0;
        bits[word] |= mask;
        fresh
    }
    pub fn contains(&self, p: Coord) -> bool {
        let (word, mask) = bit(p);
        self.0
            .get(&chunk(p))
            .is_some_and(|bits| bits[word] & mask != 0)
    }
    pub fn positions(self) -> Vec<Coord> {
        let mut result = Vec::new();
        for (c, bits) in self.0 {
            for (word, mut mask) in bits.iter().copied().enumerate() {
                while mask != 0 {
                    let index = (word * 64 + mask.trailing_zeros() as usize) as i32;
                    result.push(Coord {
                        x: c.x * 32 + index % 32,
                        y: c.y * 32 + index / 32 % 32,
                        z: c.z * 16 + index / 1024,
                    });
                    mask &= mask - 1;
                }
            }
        }
        result
    }
}
