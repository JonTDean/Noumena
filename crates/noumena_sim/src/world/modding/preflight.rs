//! Terrain admission of planned mod footprints. Every declared chunk must lie in the world, and
//! the session's footprints together may cover at most [`MAX_SESSION_CHUNKS`] unique chunks per
//! tick, taken in schedule order. A system whose footprint fails is rejected as a `Footprint`
//! plan fault, which takes effect only if the tick is admitted; the rest join the tick's
//! required chunks, so their deferred payloads are validated before anything mutates.
use bevy_math::IVec3;
use noumena_mod_host::runtime::PlanPass;
use noumena_mod_sdk::{Chunk, FaultCode};
use noumena_world::ChunkCoord;
use std::collections::BTreeSet;

/// Unique footprint chunks admitted across the session per tick.
pub const MAX_SESSION_CHUNKS: usize = 32_768;

/// Admits `pass`'s footprints in a world `extent` chunks wide, returning the admitted chunks.
pub(crate) fn admit(pass: &mut PlanPass, extent: IVec3) -> BTreeSet<ChunkCoord> {
    let (admitted, rejected) = admit_within(pass.footprints(), extent, MAX_SESSION_CHUNKS);
    for (system, message) in rejected {
        pass.reject(&system, FaultCode::Footprint, message);
    }
    admitted
}

/// The chunks admitted from `footprints` under a session `cap`, and the systems rejected.
fn admit_within(
    footprints: &[(String, Vec<Chunk>)],
    extent: IVec3,
    cap: usize,
) -> (BTreeSet<ChunkCoord>, Vec<(String, &'static str)>) {
    let inside = |c: &ChunkCoord| c.0.cmpge(IVec3::ZERO).all() && c.0.cmplt(extent).all();
    let mut admitted = BTreeSet::new();
    let mut rejected = Vec::new();
    for (system, chunks) in footprints {
        let coords = chunks.iter().map(|c| ChunkCoord(IVec3::new(c.x, c.y, c.z)));
        let coords: Vec<ChunkCoord> = coords.collect();
        if !coords.iter().all(inside) {
            rejected.push((system.clone(), "footprint chunk outside the world"));
            continue;
        }
        // A footprint is strictly ordered, so its chunks are distinct.
        let added = coords.iter().filter(|c| !admitted.contains(*c)).count();
        if admitted.len() + added > cap {
            rejected.push((system.clone(), "session footprint chunk cap"));
            continue;
        }
        admitted.extend(coords);
    }
    (admitted, rejected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprints_share_one_cap_in_schedule_order_and_must_lie_in_the_world() {
        let chunk = |x| Chunk { x, y: 0, z: 0 };
        let footprints = [
            ("a".to_owned(), vec![chunk(0), chunk(1)]),
            ("outside".to_owned(), vec![chunk(1), chunk(4)]),
            ("over".to_owned(), vec![chunk(2), chunk(3)]),
            ("shared".to_owned(), vec![chunk(1), chunk(2)]),
            ("negative".to_owned(), vec![chunk(-1)]),
        ];
        let (admitted, rejected) = admit_within(&footprints, IVec3::new(4, 1, 1), 3);
        let coords = |xs: &[i32]| {
            xs.iter()
                .map(|&x| ChunkCoord(IVec3::new(x, 0, 0)))
                .collect()
        };
        assert_eq!(
            admitted,
            coords(&[0, 1, 2]),
            "chunks already admitted cost nothing"
        );
        let rejected: Vec<_> = rejected.iter().map(|(system, _)| system.as_str()).collect();
        assert_eq!(rejected, ["outside", "over", "negative"]);
    }
}
