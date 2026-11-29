use bevy_app::App;
use bevy_ecs::prelude::*;
use noumena_sim::ecology::{EcologyConfig, EcologyPlugin, EcologyState, SeedPlan, seed_habitat};
use noumena_sim::{SimPlugin, TickPacing, WorldPlugin, world_state_hash};
use noumena_world::{Chunk, ChunkStore, MaterialRegistry, Shape, Tile, WorldGen};

pub(super) fn garden(config: EcologyConfig) -> App {
    let (generator, registry) = super::seed::small();
    let mut app = App::new();
    app.add_plugins((
        SimPlugin {
            seed: 42,
            pacing: TickPacing::Unlimited,
            max_ticks: None,
        },
        WorldPlugin {
            seed: 42,
            config: generator.config.clone(),
        },
        EcologyPlugin,
    ));
    let grass = Tile::new(
        registry.index_of("noumena.base:grass").unwrap(),
        Shape::Floor,
    );
    let ground = SeedPlan::new(&generator, config.habitat_side).unwrap();
    let mut store = ChunkStore::default();
    for chunk in ground.required_chunks() {
        store.insert_loaded(chunk, Chunk::Uniform(grass));
        store.settle(chunk);
    }
    app.insert_resource(store).insert_resource(config);
    app
}

pub(super) fn seed(app: &mut App, t: u64) -> Result<u32, String> {
    app.world_mut()
        .resource_scope(|w, mut s: Mut<EcologyState>| {
            w.resource_scope(|w, mut store: Mut<ChunkStore>| {
                seed_habitat(
                    w.resource::<WorldGen>(),
                    &mut store,
                    w.resource::<MaterialRegistry>(),
                    w.resource::<EcologyConfig>(),
                    &mut s,
                    t,
                )
                .map(|r| r.placed)
            })
        })
}

#[test]
fn fresh_world_placement_contributes_stable_ids_and_pending_time_to_hash() {
    let config = EcologyConfig {
        initial_plants: 3,
        ..Default::default()
    };
    let mut a = garden(config.clone());
    let mut b = garden(config.clone());
    assert!(a.world().resource::<EcologyState>().plants().is_empty());
    let empty = world_state_hash(a.world_mut());
    assert_eq!(seed(&mut a, 13).unwrap(), 3);
    assert_eq!(seed(&mut b, 13).unwrap(), 3);
    let planted = world_state_hash(a.world_mut());
    assert_ne!(planted, empty);
    assert_eq!(planted, world_state_hash(b.world_mut()));
    let s = a.world().resource::<EcologyState>();
    assert_eq!(s.last_id(), 3);
    for (&id, p) in s.plants() {
        assert_eq!(s.nearby_edible(p.position, 0), [id]);
        assert_eq!(p.last_accounted, 13);
        assert!(p.next_update > 13);
    }
    assert!(seed(&mut a, 14).is_err());
    assert_eq!(world_state_hash(a.world_mut()), planted);
    let mut c = garden(config);
    seed(&mut c, 14).unwrap();
    assert_ne!(world_state_hash(c.world_mut()), planted);
    b.world_mut().resource_mut::<EcologyConfig>().initial_plants += 1;
    assert_ne!(world_state_hash(b.world_mut()), planted);
}
