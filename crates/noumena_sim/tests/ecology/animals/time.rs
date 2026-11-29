use super::{founders, garden, seed};
use bevy_math::IVec3;
use noumena_sim::{
    ecology::{AnimalActivity, EcologyConfig, EcologyState, RequestedView},
    run_tick,
};
use noumena_world::WorldGen;

#[test]
fn switching_tiers_preserves_deadlines_and_counts_elapsed_needs_once() {
    let mut app = garden(EcologyConfig {
        initial_animals: 1,
        initial_plants: 0,
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    founders(&mut app, 0).unwrap();
    let founder = app.world().resource::<EcologyState>().animals()[&1];
    let full = RequestedView::clipped(
        IVec3::ZERO,
        IVec3::MAX,
        &app.world().resource::<WorldGen>().config,
    );
    let mut saw_rest = false;
    let mut recovered = false;
    for t in 1..=1700 {
        // Promote just before the first deadline; demote immediately after it.
        let active = t <= founder.next_update;
        app.insert_resource(if active {
            full
        } else {
            RequestedView::default()
        });
        let old = app.world().resource::<EcologyState>().animals()[&1];
        assert!(run_tick(app.world_mut()));
        let state = app.world().resource::<EcologyState>();
        if old.next_update != t {
            assert_eq!(state.animals()[&1], old);
            continue;
        }
        if founder.hunger as u64 + t >= 1536 {
            assert!(state.animals().is_empty());
            assert!(state.nearby_animals(old.position, 2).is_empty());
            assert!(saw_rest && recovered);
            return;
        }
        let a = state.animals()[&1];
        assert_eq!(a.next_update, t + if active { 4 } else { 64 });
        assert_eq!(a.hunger, founder.hunger + t as u32);
        assert_eq!(a.age_ticks, founder.age_ticks + t as u32);
        assert_eq!(a.last_accounted, t);
        if a.activity == AnimalActivity::Resting {
            saw_rest = true;
        }
        if old.activity == AnimalActivity::Resting && a.fatigue < old.fatigue {
            recovered = true;
        }
    }
    panic!("starvation unresolved");
}
