use super::fixtures::*;
use bevy::prelude::*;
use noumena_client::render::{LifeBatch, RenderView};
use noumena_server::{EcologyPage, Inhabitant, LifeState, ServerMessage};

fn page(x: i32, z: i32, serial: u64, ids: &[u64]) -> EcologyPage {
    let (species, appearance) = super::meadow_grass_ids();
    EcologyPage {
        coord: coord(x, z),
        level: z,
        serial,
        tick: 0,
        offset: 0,
        last: true,
        occupants: ids
            .iter()
            .map(|&id| Inhabitant {
                id,
                tile: 5,
                species,
                appearance,
                kind: LifeState::Plant { biomass: 10 },
            })
            .collect(),
    }
}

fn reset(material: &str) -> ServerMessage {
    ServerMessage::WorldReset {
        content: noumena_sim::base_packages(&[]).unwrap().content_identity(),
        seed: 0,
        config: Default::default(),
        materials: vec![material.into()],
        view: None,
    }
}

fn layers(app: &mut App) -> Vec<(i32, i32, usize)> {
    let world = app.world_mut();
    let mut q = world.query_filtered::<(&Mesh2d, &Transform), With<LifeBatch>>();
    let meshes = world.resource::<Assets<Mesh>>();
    let mut layers: Vec<_> = q
        .iter(world)
        .map(|(m, t)| {
            (
                t.translation.x as i32,
                (t.translation.z * 2.).round() as i32,
                meshes.get(m.id()).unwrap().count_vertices(),
            )
        })
        .collect();
    layers.sort();
    layers
}

#[test]
fn atomic_replacement_moves_unique_ids_and_clears_departures() {
    let mut app = view_app(5, [0, 0], [64, 32]);
    deliver(
        &mut app,
        vec![full(coord(0, 4), 4, open()), full(coord(1, 5), 5, open())],
    );
    let send = |app: &mut App, p| deliver(app, vec![ServerMessage::EcologyPage(p)]);
    send(&mut app, page(0, 4, 1, &[7, 8]));
    let old = layers(&mut app);
    assert_eq!(old.len(), 1);
    let mut start = page(1, 5, 2, &[7; 128]);
    for (n, e) in start.occupants.iter_mut().enumerate() {
        e.id = if n == 0 { 7 } else { 10 + n as u64 };
    }
    start.last = false;
    send(&mut app, start);
    assert_eq!(layers(&mut app), old, "partial snapshot displayed");
    // The new column receives its full terrain baseline while a retained slice is mid-page.
    app.world_mut().resource_mut::<RenderView>().max.x = 96;
    deliver(&mut app, vec![full(coord(2, 5), 5, open())]);
    let mut end = page(1, 5, 2, &[900]);
    end.offset = 128;
    send(&mut app, end);
    let moved = layers(&mut app);
    assert_eq!(moved.len(), 2);
    assert_eq!(moved[0].2 * 2, old[0].2, "moved ID lingered in old slice");
    assert_eq!(moved[1].2, 129 * moved[0].2);
    assert_eq!(moved[1].1 - moved[0].1, 4, "two render-z units per level");
    send(&mut app, page(0, 4, 3, &[]));
    assert_eq!(layers(&mut app), vec![moved[1]]);
    send(&mut app, page(0, 4, 1, &[7, 8]));
    assert_eq!(
        layers(&mut app),
        vec![moved[1]],
        "old payload resurrected an ID"
    );
    // A delayed former terrain baseline may have admitted old pages before the current
    // subscription starts. Its own full terrain establishes an empty ecology even then.
    deliver(&mut app, vec![full(coord(1, 5), 5, open())]);
    assert!(layers(&mut app).is_empty());
    send(&mut app, page(1, 5, 4, &[10]));
    send(&mut app, page(1, 5, 5, &[]));
    assert!(layers(&mut app).is_empty());
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 0);
}

#[test]
fn life_obeys_level_exit_and_palette_acceptance() {
    let mut app = view_app(5, [0, 0], [64, 32]);

    deliver(
        &mut app,
        vec![
            full(coord(0, 4), 4, open()),
            ServerMessage::EcologyPage(page(0, 4, 1, &[1])),
            ServerMessage::EcologyPage(page(0, 0, 2, &[2])),
        ],
    );
    assert_eq!(layers(&mut app).len(), 1);
    deliver(
        &mut app,
        vec![
            reset("unknown"),
            ServerMessage::EcologyPage(page(0, 4, 3, &[])),
        ],
    );
    assert_eq!(layers(&mut app).len(), 1);
    deliver(&mut app, vec![reset("noumena.base:air")]);
    assert!(layers(&mut app).is_empty());
    deliver(
        &mut app,
        vec![
            full(coord(0, 1), 1, open()),
            ServerMessage::EcologyPage(page(0, 1, 1, &[1])),
        ],
    );
    assert_eq!(layers(&mut app).len(), 1);
    app.world_mut().resource_mut::<RenderView>().level = 6;
    app.update();
    assert!(layers(&mut app).is_empty());
}

#[test]
fn package_mismatch_rejects_the_announcement_and_following_ecology() {
    for announcement in [
        ServerMessage::WorldReset {
            content: 0,
            seed: 2,
            config: default(),
            materials: vec!["noumena.base:air".into()],
            view: None,
        },
        ServerMessage::ReloadResult {
            request: noumena_server::ReloadRequestId::allocate(),
            baseline_follows: false,
            result: Ok(noumena_server::Reloaded {
                tick: 42,
                content: 0,
            }),
        },
    ] {
        let mut app = view_app(5, [0, 0], [32, 32]);
        let terrain = full(coord(0, 5), 5, open());
        deliver(
            &mut app,
            vec![
                terrain.clone(),
                ServerMessage::EcologyPage(page(0, 5, 1, &[19])),
            ],
        );
        assert!(!layers(&mut app).is_empty());
        deliver(
            &mut app,
            vec![
                announcement,
                terrain,
                ServerMessage::EcologyPage(page(0, 5, 2, &[19])),
            ],
        );
        assert!(layers(&mut app).is_empty());
        assert!(
            app.world()
                .resource::<noumena_client::ClientModStatus>()
                .0
                .contains("package mismatch")
        );
    }
}

#[test]
fn rematched_content_waits_for_a_fresh_baseline_before_forwarding_pages() {
    use noumena_client::ServerMessages;
    let mut app = view_app(5, [0, 0], [32, 32]);
    let reload = |content| ServerMessage::ReloadResult {
        request: noumena_server::ReloadRequestId::allocate(),
        baseline_follows: false,
        result: Ok(noumena_server::Reloaded { content, tick: 9 }),
    };
    let base = noumena_sim::base_packages(&[]).unwrap().content_identity();
    let terrain = full(coord(0, 5), 5, open());
    let ecology = ServerMessage::EcologyPage(page(0, 5, 1, &[19]));
    app.world_mut().resource_mut::<ServerMessages>().0 = vec![
        reload(base ^ 1),
        reload(base),
        terrain.clone(),
        ecology.clone(),
    ];
    app.update();
    let received = &app.world().resource::<ServerMessages>().0;
    assert!(!received.contains(&ecology) && !received.contains(&terrain));
    deliver(&mut app, vec![reset("noumena.base:air"), terrain, ecology]);
    assert_eq!(layers(&mut app).len(), 1);
}
