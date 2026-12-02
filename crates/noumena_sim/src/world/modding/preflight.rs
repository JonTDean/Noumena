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
        let chunk = |x, y, z| Chunk { x, y, z };
        let footprints = [
            ("a", vec![chunk(0, 0, 0), chunk(1, 1, 2)]),
            // Its in-world chunk is its own, so admitting part of it would show.
            ("outside", vec![chunk(3, 1, 0), chunk(4, 0, 0)]),
            ("over", vec![chunk(2, 0, 0), chunk(3, 0, 0)]),
            ("shared", vec![chunk(1, 1, 2), chunk(2, 0, 0)]),
            // Each face of the world on its own.
            ("x-", vec![chunk(-1, 0, 0)]),
            ("y+", vec![chunk(0, 2, 0)]),
            ("y-", vec![chunk(0, -1, 0)]),
            ("z+", vec![chunk(0, 0, 3)]),
            ("z-", vec![chunk(0, 0, -1)]),
        ]
        .map(|(system, chunks)| (system.to_owned(), chunks));
        let (admitted, rejected) = admit_within(&footprints, IVec3::new(4, 2, 3), 3);
        let expected = [(0, 0, 0), (1, 1, 2), (2, 0, 0)].map(|(x, y, z)| IVec3::new(x, y, z));
        let expected: BTreeSet<_> = expected.into_iter().map(ChunkCoord).collect();
        assert_eq!(admitted, expected, "chunks already admitted cost nothing");
        // Each for the right reason: the cap is full by the time the faces are tried.
        let outside = "footprint chunk outside the world";
        let mut expected = vec![
            ("outside", outside),
            ("over", "session footprint chunk cap"),
        ];
        expected.extend(["x-", "y+", "y-", "z+", "z-"].map(|system| (system, outside)));
        let rejected: Vec<_> = rejected.iter().map(|(s, why)| (s.as_str(), *why)).collect();
        assert_eq!(rejected, expected);
    }
}
