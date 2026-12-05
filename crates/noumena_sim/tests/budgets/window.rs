//! The same 384×384 seed-0 garden and camera as the original combined limit measurement.
use super::world;
use bevy_math::Vec2;
use noumena_sim::{
    ModDiagnostics,
    ecology::{EcologyState, RequestedView},
    run_tick, world_state_hash,
};
use noumena_world::{
    DEFAULT_ZOOM, REFERENCE_VIEWPORT, VIEW_LEVELS_BELOW, WorldConfig, view_region,
};

fn combined(fuel: Option<u64>) -> u64 {
    let mut app = world(fuel, 0);
    let (lo, hi) = view_region(
        Vec2::new(2455., 2063.),
        DEFAULT_ZOOM,
        REFERENCE_VIEWPORT,
        45,
        VIEW_LEVELS_BELOW,
    );
    app.insert_resource(RequestedView::clipped(lo, hi, &WorldConfig::default()));
    for tick in 1..=1088 {
        assert!(run_tick(app.world_mut()));
        let faults = &app.world().resource::<ModDiagnostics>().0;
        assert!(faults.is_empty(), "tick {tick}: {faults:?}");
    }
    assert_eq!(
        app.world().resource::<EcologyState>().population_counts(),
        (86_726, 17_590)
    );
    world_state_hash(app.world_mut())
}
#[test]
#[ignore = "full 1,088-tick combined scale qualification, run explicitly with the allocator isolated"]
fn combined_window_matches_native_and_wasm() {
    assert_eq!(
        combined(None),
        combined(Some(noumena_mod_host::runtime::INVOCATION_FUEL))
    );
}
