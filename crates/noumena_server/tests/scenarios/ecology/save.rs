#[path = "admission/mod.rs"]
mod admission;
#[path = "migration.rs"]
mod migration;
#[path = "replay.rs"]
mod replay;
use crate::support::{Server, config};
use bevy_math::IVec3;
use noumena_server::{ClientMessage, load_world, save_world};
use noumena_sim::ecology::{EcologyState, RequestedView};

#[test]
fn new_world_seeds_both_populations_and_load_restores_the_saved_tier() {
    let mut server = Server::new(&config());
    server.send(ClientMessage::NewWorld {
        seed: 0,
        config: Default::default(),
    });
    let state = server
        .app
        .world()
        .get_resource::<EcologyState>()
        .expect("fresh ecology installed");
    assert_eq!(state.population_counts(), (96, 16));
    let founders = state.animals().clone();
    assert!(founders.values().any(|a| ![4, 64].contains(&a.next_update)));
    let anchor = state.plants()[&1].position;
    server.send(ClientMessage::ViewRegion {
        min: anchor,
        max: anchor + IVec3::ONE,
    });
    let view = *server.app.world().resource::<RequestedView>();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("fresh");
    save_world(server.app.world_mut(), &path, anchor).unwrap();
    server.send(ClientMessage::ViewRegion {
        min: IVec3::ZERO,
        max: IVec3::ZERO,
    });
    assert_eq!(load_world(server.app.world_mut(), &path).unwrap(), anchor);
    assert_eq!(
        server
            .app
            .world()
            .resource::<EcologyState>()
            .population_counts(),
        (96, 16)
    );
    assert_eq!(
        server.app.world().resource::<EcologyState>().animals(),
        &founders
    );
    assert_eq!(*server.app.world().resource::<RequestedView>(), view);
}
