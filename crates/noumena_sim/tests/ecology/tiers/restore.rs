use crate::plants::{garden, seed};
use noumena_sim::ecology::{
    EcologyConfig, EcologyState, RequestedView,
    persistence::{restore, snapshot},
};
use noumena_world::WorldGen;

#[test]
fn restore_rebuilds_food_and_root_indexes_and_rejects_duplicate_roots() {
    let config = EcologyConfig {
        initial_plants: 2,
        ..Default::default()
    };
    let mut app = garden(config.clone());
    seed(&mut app, 0).unwrap();
    let original = app.world().resource::<EcologyState>();
    let generator = app.world().resource::<WorldGen>();
    let mut data = snapshot(original, &config, RequestedView::default()).unwrap();
    let (state, cfg, view) = restore(data.clone(), generator, 0).unwrap();
    assert_eq!(snapshot(&state, &cfg, view).unwrap(), data);
    for (&id, p) in state.plants() {
        assert_eq!(state.nearby_edible(p.position, 0), [id]);
        let c = noumena_world::ChunkCoord::of(p.position);
        assert!(
            state
                .plants_on(c, p.position.z)
                .any(|(found, _)| found == id)
        );
    }
    data.plants[1].position = data.plants[0].position;
    assert!(restore(data, generator, 0).is_err());
}

#[test]
fn grazed_plant_can_cross_its_lifespan_before_the_next_mortality_batch() {
    let cfg = EcologyConfig {
        initial_plants: 4,
        lifespan: 1.try_into().unwrap(),
        ..Default::default()
    };
    let mut app = garden(cfg.clone());
    seed(&mut app, 0).unwrap();
    assert!(noumena_sim::run_tick(app.world_mut()));
    let mut state = app.world_mut().resource_mut::<EcologyState>();
    let id = *state.plants().keys().next().unwrap();
    assert_eq!(state.consume(id, 1, 1, &cfg), 1);
    assert_eq!(state.plants()[&id].age_ticks, 1);
    let data = snapshot(&state, &cfg, RequestedView::default()).unwrap();
    let deadline = state.plants()[&id].next_update;
    assert!(deadline > 1);
    let (restored, cfg, tier) =
        restore(data.clone(), app.world().resource::<WorldGen>(), 1).unwrap();
    assert_eq!(snapshot(&restored, &cfg, tier).unwrap(), data);
    let mut resumed = garden(cfg.clone());
    noumena_sim::reset_clock(resumed.world_mut(), 42, 1, noumena_sim::SimSpeed::X1);
    resumed.insert_resource(restored).insert_resource(tier);
    for tick in 2..=deadline {
        assert!(noumena_sim::run_tick(app.world_mut()));
        assert!(noumena_sim::run_tick(resumed.world_mut()));
        let original = app.world().resource::<EcologyState>();
        let restored = resumed.world().resource::<EcologyState>();
        assert_eq!(
            snapshot(original, &cfg, tier).unwrap(),
            snapshot(restored, &cfg, tier).unwrap(),
            "tick {tick}"
        );
        assert_eq!(
            original.plants().contains_key(&id),
            tick < deadline,
            "tick {tick}"
        );
    }
}

#[test]
fn format_three_restores_registered_species_and_uses_schema_invariants() {
    use noumena_sim::{
        base_packages,
        ecology::persistence::{restore_session, snapshot_session},
    };
    let mut app = garden(Default::default());
    seed(&mut app, 0).unwrap();
    let world = app.world();
    let config = EcologyConfig::default();
    let ecology = world.resource::<EcologyState>();
    let set = base_packages(&[]).unwrap();
    let mut data = snapshot_session(ecology, &config, RequestedView::default());
    let first = data.plants.first_mut().unwrap();
    first.biomass = 999;
    let (restored, _, _) = restore_session(
        data.clone(),
        ecology.last_id(),
        None,
        set.registry(),
        world.resource(),
        7000,
    )
    .unwrap();
    assert_eq!(restored.plants().values().next().unwrap().biomass, 999);
    data.plants[0].species = set.registry().id("noumena.base:air").unwrap();
    assert!(
        restore_session(
            data,
            ecology.last_id(),
            None,
            set.registry(),
            world.resource(),
            7000
        )
        .is_err()
    );
}
