use super::fixtures::{deliver, view_app};
use bevy::prelude::*;
use noumena_client::render::{LifeBatch, RenderView};
use noumena_server::{ClientMessage, ServerConfig, ServerMessage, add_protocol, build_server_app};
use noumena_sim::{
    SimSpeed,
    ecology::{EcologyConfig, EcologyState, seed_habitat},
    run_tick,
};
use noumena_world::{CHUNK_SIZE_XY, ChunkStore};
use std::sync::mpsc;

#[test]
fn returning_to_an_empty_slice_retires_delayed_life_from_its_previous_subscription() {
    let mut server = build_server_app(&ServerConfig {
        speed: SimSpeed::Paused,
        ..default()
    });
    let config = EcologyConfig {
        initial_plants: 1,
        plant_interval: 1u16.try_into().unwrap(),
        growth_ticks: 1u16.try_into().unwrap(),
        lifespan: 6u32.try_into().unwrap(),
        ..default()
    };
    let mut ecology = EcologyState::default();
    server
        .world_mut()
        .resource_scope(|w, mut store: Mut<ChunkStore>| {
            seed_habitat(
                w.resource(),
                &mut store,
                w.resource(),
                &config,
                &mut ecology,
                0,
            )
            .unwrap();
        });
    let a = ecology.plants().values().next().unwrap().position;
    let b = a + IVec3::X * CHUNK_SIZE_XY;
    server.insert_resource(config).insert_resource(ecology);
    let (command, input) = mpsc::channel();
    let (output, wire) = mpsc::channel();
    add_protocol(&mut server, input, output);
    let mut client = view_app(a.z, a.xy().to_array(), (a.xy() + IVec2::ONE).to_array());
    let subscribe = |p: IVec3, client: &mut App| {
        *client.world_mut().resource_mut::<RenderView>() = RenderView {
            min: p.xy(),
            max: p.xy() + IVec2::ONE,
            level: p.z,
        };
        client.update();
        command
            .send(ClientMessage::ViewRegion {
                min: p,
                max: p + IVec3::ONE,
            })
            .unwrap();
    };
    let visible = |client: &mut App| {
        let world = client.world_mut();
        world
            .query::<&LifeBatch>()
            .iter(world)
            .map(|b| b.plants)
            .sum::<usize>()
    };

    subscribe(a, &mut client);
    server.update();
    server.update();
    deliver(&mut client, wire.try_iter().collect());
    assert_eq!(visible(&mut client), 1);

    assert!(run_tick(server.world_mut()));
    server.update();
    let delayed: Vec<_> = wire.try_iter().collect();
    assert!(
        delayed
            .iter()
            .any(|m| matches!(m,ServerMessage::EcologyPage(p) if p.last && p.occupants.len() == 1))
    );

    subscribe(b, &mut client);
    assert_eq!(visible(&mut client), 0);
    server.update();
    for _ in 0..6 {
        assert!(run_tick(server.world_mut()));
    }
    assert_eq!(
        server
            .world()
            .resource::<EcologyState>()
            .population_counts(),
        (0, 0)
    );
    server.update();

    subscribe(a, &mut client);
    server.update();
    server.update();
    // FIFO in each direction: the old nonempty page reaches A after the camera returns,
    // followed by all traffic from the B and second A subscriptions.
    deliver(&mut client, delayed);
    assert_eq!(
        visible(&mut client),
        0,
        "orphan page arrived before any returning terrain"
    );
    deliver(&mut client, wire.try_iter().collect());
    assert_eq!(
        visible(&mut client),
        0,
        "former subscription resurrected the dead plant"
    );
}
