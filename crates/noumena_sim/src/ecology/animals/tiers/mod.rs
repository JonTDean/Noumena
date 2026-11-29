pub(crate) mod terrain;
use bevy_ecs::prelude::Resource;
use bevy_math::IVec3;
use noumena_core::StateHasher;
use noumena_world::{ChunkCoord, WorldConfig};

/// Requested chunk bounds before the active margin; independent of stream delivery.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RequestedView(Option<(ChunkCoord, ChunkCoord)>);

impl RequestedView {
    /// Clip half-open tile coordinates. Empty, reversed and fully out-of-world requests go ambient.
    pub fn clipped(min: IVec3, max: IVec3, config: &WorldConfig) -> Self {
        let extent = IVec3::new(
            config.width as i32,
            config.depth as i32,
            config.levels as i32,
        );
        let low = min.max(IVec3::ZERO);
        let high = max.min(extent);
        Self(
            low.cmplt(high)
                .all()
                .then(|| (ChunkCoord::of(low), ChunkCoord::of(high - IVec3::ONE))),
        )
    }

    pub fn bounds(self) -> Option<(ChunkCoord, ChunkCoord)> {
        self.0
    }

    /// One chunk of activity margin on all six faces, including corners.
    pub fn active(self, c: ChunkCoord) -> bool {
        self.0.is_some_and(|(low, high)| {
            c.0.cmpge(low.0 - IVec3::ONE).all() && c.0.cmple(high.0 + IVec3::ONE).all()
        })
    }

    pub(in crate::ecology) fn write_hash(self, h: &mut StateHasher) {
        h.write_u64(self.0.is_some().into());
        if let Some((low, high)) = self.0 {
            for c in [low, high] {
                for v in c.0.to_array() {
                    h.write_bytes(&v.to_le_bytes());
                }
            }
        }
    }
}
