mod restore;
use super::plants::garden;
use bevy_math::IVec3;
use noumena_sim::ecology::{EcologyConfig, RequestedView};
use noumena_sim::world_state_hash;
use noumena_world::{ChunkCoord, WorldConfig};

#[test]
fn clipped_requested_chunks_have_an_active_margin_and_hash_without_delivery() {
    let cfg = WorldConfig::default();
    let view = RequestedView::clipped(IVec3::splat(-99), IVec3::new(33, 1, 1), &cfg);
    assert_eq!(
        view.bounds(),
        Some((ChunkCoord(IVec3::ZERO), ChunkCoord(IVec3::X)))
    );
    assert!(view.active(ChunkCoord(IVec3::new(2, 1, 1))));
    assert!(!view.active(ChunkCoord(IVec3::new(3, 0, 0))));
    let empty = RequestedView::clipped(IVec3::MAX, IVec3::MIN, &cfg);
    assert_eq!(empty, RequestedView::default());
    assert!(!empty.active(ChunkCoord(IVec3::ZERO)));
    let mut app = garden(EcologyConfig::default());
    let initial = world_state_hash(app.world_mut());
    app.insert_resource(view);
    assert_ne!(world_state_hash(app.world_mut()), initial);
    app.insert_resource(empty);
    assert_eq!(world_state_hash(app.world_mut()), initial);
}
