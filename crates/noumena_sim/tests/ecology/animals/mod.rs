mod cold;
mod life;
mod paths;
mod time;
use super::plants::{garden, seed};
use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_sim::ecology::{EcologyConfig, EcologyState, SeedReport, seed_animals};
use noumena_world::{ChunkStore, MaterialRegistry, WorldGen};

pub(super) fn founders(app: &mut App, t: u64) -> Result<SeedReport, String> {
    app.world_mut()
        .resource_scope(|w, mut state: Mut<EcologyState>| {
            w.resource_scope(|w, mut store: Mut<ChunkStore>| {
                seed_animals(
                    w.resource::<WorldGen>(),
                    &mut store,
                    w.resource::<MaterialRegistry>(),
                    w.resource::<EcologyConfig>(),
                    &mut state,
                    t,
                )
            })
        })
}

#[test]
fn animal_founders_share_ids_use_local_capacity_and_preserve_absolute_timing() {
    let mut app = garden(EcologyConfig {
        initial_animals: 200,
        animals_per_chunk: 3,
        ..Default::default()
    });
    assert!(founders(&mut app, 7).is_err());
    let plants = seed(&mut app, 7).unwrap();
    let report = founders(&mut app, 7).unwrap();
    assert!((1..=6).contains(&report.placed));
    assert_eq!(report.shortfall(), 200 - report.placed);
    let state = app.world().resource::<EcologyState>();
    assert_eq!(
        state.population_counts(),
        (plants as usize, report.placed as usize)
    );
    for (&id, a) in state.animals() {
        assert!(id > u64::from(plants));
        assert_eq!(a.last_accounted, 7);
        assert!(a.next_update > 7);
        assert!(state.nearby_animals(a.position, 0).contains(&id));
    }
    assert!(founders(&mut app, 7).is_err());
}

#[test]
fn grazer_founders_use_their_own_reproducible_site_sample() {
    let mut app = garden(EcologyConfig {
        initial_animals: 12,
        initial_plants: 12,
        ..Default::default()
    });
    seed(&mut app, 0).unwrap();
    founders(&mut app, 0).unwrap();
    let state = app.world().resource::<EcologyState>();
    let plants: Vec<_> = state.plants().values().map(|p| p.position).collect();
    let herd: Vec<_> = state.animals().values().map(|a| a.position).collect();
    assert_ne!(plants, herd);
    let mut replay = garden(app.world().resource::<EcologyConfig>().clone());
    seed(&mut replay, 0).unwrap();
    founders(&mut replay, 0).unwrap();
    assert_eq!(
        noumena_sim::world_state_hash(app.world_mut()),
        noumena_sim::world_state_hash(replay.world_mut())
    );
}

#[test]
fn arbitrary_founder_seeding_time_round_trips_but_a_forged_phase_is_rejected() {
    use noumena_sim::ecology::{
        RequestedView,
        persistence::{restore, snapshot},
    };
    let mut app = garden(EcologyConfig::default());
    let t = 79;
    seed(&mut app, t).unwrap();
    founders(&mut app, t).unwrap();
    let world = app.world();
    let mut data = snapshot(world.resource(), world.resource(), RequestedView::default()).unwrap();
    let generator = world.resource::<WorldGen>();
    let (state, config, tier) = restore(data.clone(), generator, t).unwrap();
    assert_eq!(snapshot(&state, &config, tier).unwrap(), data);
    let founder = &mut data.animals[0];
    founder.next_update = if founder.next_update == t + 1 {
        t + 2
    } else {
        t + 1
    };
    assert!(restore(data, generator, t).is_err());
}
