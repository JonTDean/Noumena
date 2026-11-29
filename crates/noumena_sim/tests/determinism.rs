use bevy_app::App;
use bevy_math::IVec3;
use noumena_core::SimTick;
use noumena_sim::{SimPlugin, TickPacing, WorldPlugin, world_state_hash};
use noumena_world::{ChunkStore, MaterialRegistry, Shape, Tile, WorldConfig, WorldGen};

fn app(seed: u64, ticks: u64) -> App {
    let config = WorldConfig {
        width: 2048,
        depth: 2048,
        ..WorldConfig::default()
    };
    let mut app = App::new();
    app.add_plugins((
        bevy_time::TimePlugin,
        SimPlugin {
            seed,
            pacing: TickPacing::Unlimited,
            max_ticks: Some(ticks),
        },
        WorldPlugin { seed, config },
    ));
    app
}

fn finish(mut app: App) -> (SimTick, u64) {
    let mut updates = 0;
    while app.should_exit().is_none() {
        app.update();
        updates += 1;
        assert!(updates <= 10_000, "simulation did not stop");
    }
    let tick = *app.world().resource::<SimTick>();
    (tick, world_state_hash(app.world_mut()))
}

fn run(seed: u64, ticks: u64) -> (SimTick, u64) {
    finish(app(seed, ticks))
}

#[test]
fn same_seed_same_hash_after_600_ticks() {
    assert_eq!(run(42, 600), run(42, 600));
}

#[test]
fn different_seed_different_hash() {
    assert_ne!(run(42, 600).1, run(43, 600).1);
}

#[test]
fn stops_exactly_at_max_ticks() {
    assert_eq!(run(42, 600).0, SimTick(600));
}

#[test]
fn zero_max_ticks_exits_without_ticking() {
    assert_eq!(run(42, 0).0, SimTick(0));
}

#[test]
fn edit_changes_hash() {
    let (mut edited, untouched) = (app(42, 20), app(42, 20));
    for _ in 0..5 {
        edited.update();
    }
    let world = edited.world_mut();
    let granite = world
        .resource::<MaterialRegistry>()
        .index_of("noumena.base:granite")
        .unwrap();
    world.resource_scope(|world, mut store: bevy_ecs::prelude::Mut<ChunkStore>| {
        let world_gen = world.resource::<WorldGen>();
        let tile = Tile::new(granite, Shape::Solid).with_flags(1);
        store.set_tile(world_gen, IVec3::new(1000, 1000, 30), tile);
    });
    let (edited_tick, edited_hash) = finish(edited);
    let (tick, hash) = finish(untouched);
    assert_eq!(edited_tick, tick);
    assert_ne!(edited_hash, hash);
}
