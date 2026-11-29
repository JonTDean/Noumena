//! A chunk's tiles, stored in whichever form suits its state: uniform when every tile is the same,
//! dense while active, compressed when cold or on disk. Every form hashes the same for the same tiles.

pub mod codec;

pub use codec::CodecError;
