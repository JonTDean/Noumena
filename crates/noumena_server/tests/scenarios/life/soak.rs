use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_liquid::LiquidPlugin;
use noumena_sim::{
    SimPlugin, TickPacing, WorldPlugin,
    ecology::{EcologyConfig, EcologyPlugin, EcologyState, seed_animals, seed_habitat},
    run_tick,
};
use noumena_world::{ChunkStore, MaterialRegistry, WorldConfig, WorldGen};

#[test]
fn headless_default_habitat_breeds_and_turns_over_without_extinction() {
    let mut app = App::new();
    app.add_plugins((
        SimPlugin {
            seed: 0,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 0,
            config: WorldConfig::default(),
        },
        LiquidPlugin,
        EcologyPlugin,
    ));
    app.world_mut()
        .resource_scope(|w, mut state: Mut<EcologyState>| {
            w.resource_scope(|w, mut store: Mut<ChunkStore>| {
                let g = w.resource::<WorldGen>();
                let cfg = w.resource::<EcologyConfig>();
                let reg = w.resource::<MaterialRegistry>();
                assert_eq!(
                    seed_habitat(g, &mut store, reg, cfg, &mut state, 0)
                        .unwrap()
                        .shortfall(),
                    0
                );
                assert_eq!(
                    seed_animals(g, &mut store, reg, cfg, &mut state, 0)
                        .unwrap()
                        .shortfall(),
                    0
                );
            });
        });
    let mut previous = (96, 16);
    let mut min = previous;
    let mut max = previous;
    let mut births = (0, 0);
    let mut deaths = (0, 0);
    let mut old_age = 0;
    for t in 1..=8192 {
        let state = app.world().resource::<EcologyState>();
        let last = state.last_id();
        let elderly: Vec<_> = state
            .animals()
            .iter()
            .filter(|(_, a)| {
                a.next_update == t && u64::from(a.age_ticks) + t - a.last_accounted >= 4608
            })
            .map(|(&id, _)| id)
            .collect();
        assert!(run_tick(app.world_mut()));
        let state = app.world().resource::<EcologyState>();
        let count = state.population_counts();
        let born = (
            state.plants().range((last + 1)..).count(),
            state.animals().range((last + 1)..).count(),
        );
        for (id, a) in state.animals().range((last + 1)..) {
            assert_eq!((a.age_ticks, a.last_accounted), (0, t));
            assert!(a.next_update > t);
            assert!(state.nearby_animals(a.position, 0).contains(id));
        }
        for id in elderly {
            assert!(!state.animals().contains_key(&id));
            old_age += 1;
        }
        births.0 += born.0;
        births.1 += born.1;
        deaths.0 += previous.0 + born.0 - count.0;
        deaths.1 += previous.1 + born.1 - count.1;
        min = (min.0.min(count.0), min.1.min(count.1));
        max = (max.0.max(count.0), max.1.max(count.1));
        previous = count;
    }
    eprintln!(
        "8192 ticks: final {previous:?}, min {min:?}, max {max:?}, births {births:?}, deaths {deaths:?}, old-age grazers {old_age}"
    );
    assert!(min.0 > 0 && min.1 > 0 && births.0 > 0 && births.1 > 0 && deaths.0 > 0 && old_age > 0);
}
