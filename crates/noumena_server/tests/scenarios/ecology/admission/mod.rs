mod cold;
mod decisions;
mod transient;
use super::{replay::scenario, *};
use crate::status;
use noumena_save::{
    SaveData,
    ecology::{Activity, EcologyData},
    write_save_ecology,
};
use noumena_server::ServerMessage;
use noumena_sim::{WorldReadError, ecology::persistence::snapshot};
use noumena_world::{ChunkStore, to_save};
use std::path::Path;

fn capture(server: &Server) -> (SaveData, EcologyData) {
    let w = server.app.world();
    let terrain = to_save(w.resource(), w.resource(), w.resource(), 10, 0, IVec3::ZERO).unwrap();
    (
        terrain,
        snapshot(w.resource(), w.resource(), *w.resource()).unwrap(),
    )
}

fn rejected(server: &mut Server, path: &Path) {
    let before = status(&mut server.app);
    let tier = *server.app.world().resource::<RequestedView>();
    let messages = server.send(ClientMessage::Load(path.to_owned()));
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, ServerMessage::LoadResult(Err(_)))),
        "{messages:?}"
    );
    assert!(
        !messages
            .iter()
            .any(|m| matches!(m, ServerMessage::WorldReset { .. }))
    );
    assert_eq!(status(&mut server.app), before);
    assert_eq!(*server.app.world().resource::<RequestedView>(), tier);
    assert!(!server.app.world().contains_resource::<WorldReadError>());
    // The one requested slice had already arrived. A silently reset stream would send it again.
    assert!(
        !server
            .send(ClientMessage::ViewRegion {
                min: super::replay::FOOD,
                max: super::replay::FOOD + IVec3::ONE
            })
            .iter()
            .any(|m| matches!(m, ServerMessage::ChunkSlice { .. }))
    );
}

#[test]
fn malformed_candidates_preserve_live_ecology_clock_view_and_subscription() {
    let mut live = scenario();
    let (mut terrain, original) = capture(&live);
    let hashes = live.app.world().resource::<ChunkStore>().chunk_hashes();
    terrain.header.speed = 2;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("candidate");
    let corruptions: &[fn(&mut EcologyData)] = &[
        |e| e.plants[1].id = e.plants[0].id,
        |e| e.animals[2].id = e.plants[0].id,
        |e| e.last_id = 1,
        |e| e.animals[0].position[0] = -1,
        |e| e.plants[0].position[2] = i32::MAX,
        |e| e.habitat.as_mut().unwrap().0[0] = i32::MIN,
        |e| e.view = Some(([0; 3], [i32::MAX; 3])),
        |e| e.config.habitat_side = u16::MAX,
        |e| e.config.growth_ticks = 0,
        |e| e.plants[0].next_update = 10,
        |e| e.plants[0].growth_remainder = 128,
        |e| e.animals[0].next_update = 1000,
        |e| e.animals[0].last_accounted = 11,
        |e| e.animals[0].species = 2,
        |e| e.plants[0].species = 2,
        |e| {
            e.animals[0].hunger = 128;
            e.animals[0].activity = Activity::Seeking(5);
        },
        |e| {
            e.animals[0].hunger = 128;
            e.animals[0].activity = Activity::Seeking(7);
        },
        |e| e.plants[1].position = e.plants[0].position,
        |e| e.config.animals_per_chunk = 2,
        |e| e.config.plants_per_chunk = 1,
        |e| e.animals_seeded = false,
        |e| e.plants[0].age_ticks = u32::MAX,
        |e| e.animals[0].activity = Activity::Resting, // zero fatigue
    ];
    for corrupt in corruptions {
        let mut candidate = original.clone();
        corrupt(&mut candidate);
        write_save_ecology(&path, &terrain, &[], &hashes, &candidate).unwrap();
        rejected(&mut live, &path);
    }
    write_save_ecology(&path, &terrain, &[], &hashes, &original).unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    let mut at = 12;
    for _ in 0..2 {
        at += 12 + u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    }
    bytes[at + 12] ^= 0x80;
    std::fs::write(&path, &bytes).unwrap();
    rejected(&mut live, &path);
    bytes[8..12].copy_from_slice(&3u32.to_le_bytes());
    std::fs::write(&path, bytes).unwrap();
    rejected(&mut live, &path);
}
