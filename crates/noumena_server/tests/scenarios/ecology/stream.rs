use super::{
    replay::{FOOD, scenario},
    *,
};
use noumena_server::ServerMessage;
use noumena_sim::run_tick;
use noumena_world::ChunkCoord;

fn ids(messages: Vec<ServerMessage>) -> Vec<u64> {
    messages
        .into_iter()
        .flat_map(|m| match m {
            ServerMessage::EcologyPage(page) => {
                assert_eq!((page.coord, page.level), (ChunkCoord::of(FOOD), FOOD.z));
                assert!(page.last);
                page.occupants.into_iter().map(|e| e.id).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn subscribed_life_tracks_births_deaths_and_view_return() {
    let mut server = scenario();
    let mut first = ids(server.update());
    first.sort();
    assert_eq!(first, [1, 2, 3, 4, 5, 6]);
    for _ in 11..=15 {
        assert!(run_tick(server.app.world_mut()));
    }
    let mut changed = ids(server.update());
    changed.sort();
    assert_eq!(changed, [1, 4, 5, 7]);
    let elsewhere = FOOD + IVec3::Z;
    assert!(
        ids(server.send(ClientMessage::ViewRegion {
            min: elsewhere,
            max: elsewhere + IVec3::ONE
        }))
        .is_empty()
    );
    assert!(ids(server.update()).is_empty());
    server.send(ClientMessage::ViewRegion {
        min: FOOD,
        max: FOOD + IVec3::ONE,
    });
    let mut returned = ids(server.update());
    returned.sort();
    assert_eq!(returned, changed);
}
