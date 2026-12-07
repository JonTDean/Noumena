use super::*;
use noumena_save::ecology::{Activity, Animal, Config, EcologyData, Plant};
use noumena_server::LifeState;
use noumena_sim::ecology::{EcologyState, persistence::restore};
use std::collections::{BTreeMap, BTreeSet};

fn animal(id: u64, position: IVec3) -> Animal {
    Animal {
        id,
        species: 0,
        position: position.to_array(),
        hunger: 128,
        fatigue: 0,
        age_ticks: 0,
        reproduce_after: 64,
        last_accounted: 0,
        next_update: 4,
        activity: Activity::Wandering,
    }
}

fn install(server: &mut Server, root: IVec3, animals: Vec<Animal>) {
    let w = server.app.world_mut();
    let data = EcologyData {
        config: Config {
            habitat_side: 320,
            animals_per_chunk: 4000,
            plant_interval: 1,
            ..Default::default()
        },
        habitat: Some(([0, 0], [319, 319])),
        animals_seeded: true,
        last_id: animals.last().unwrap().id,
        plants: vec![Plant {
            id: 1,
            species: 0,
            position: root.to_array(),
            biomass: 30,
            age_ticks: 0,
            growth_remainder: 0,
            last_accounted: 0,
            next_update: 1,
        }],
        animals,
        view: None,
    };
    let (state, cfg, _) = restore(data, w.resource(), 0).unwrap();
    w.insert_resource(state);
    w.insert_resource(cfg);
}

#[test]
fn dense_churning_snapshot_is_bounded_immutable_and_fair_to_terrain_and_other_life() {
    let mut server = Server::new(&config());
    let center = IVec3::new(158, 158, 5);
    let neighbour = center + 32 * IVec3::X;
    let mut herd: Vec<_> = (2..=2301).map(|id| animal(id, center)).collect();
    herd.push(animal(2302, neighbour));
    install(&mut server, center, herd);
    let view = ClientMessage::ViewRegion {
        min: IVec3::new(0, 0, 5),
        max: IVec3::new(320, 320, 6),
    };
    let initial = server.send(view);
    let mut terrain = initial.iter().filter_map(slice_key).count();
    let mut snapshots = BTreeMap::<u64, Vec<u64>>::new();
    let mut complete = Vec::new();
    let mut frozen_food = None;
    let mut mixed = false;
    for batch in 0..6 {
        let messages = server.update();
        let ground = messages.iter().filter_map(slice_key).count();
        let mut pages = 0;
        for message in messages {
            if let ServerMessage::EcologyPage(page) = &message {
                pages += 1;
                let bytes = postcard::to_stdvec(&message).unwrap();
                assert!(bytes.len() <= noumena_server::MAX_LIFE_PAGE_BYTES);
                assert_eq!(
                    postcard::from_bytes::<ServerMessage>(&bytes).unwrap(),
                    message
                );
                assert!(page.occupants.len() <= 128);
                let ids = snapshots.entry(page.serial).or_default();
                assert_eq!(page.offset as usize, ids.len());
                ids.extend(page.occupants.iter().map(|e| e.id));
                if frozen_food.is_none() {
                    frozen_food = page.occupants.iter().find(|e| e.id == 1).map(|e| e.kind);
                }
                if page.last {
                    complete.push((page.coord, page.serial));
                }
            }
        }
        mixed |= ground > 0 && pages > 0;
        assert!(pages <= 16 && pages + ground <= 64);
        terrain += ground;
        if batch < 3 {
            let cfg = server
                .app
                .world()
                .resource::<noumena_sim::ecology::EcologyConfig>()
                .clone();
            assert_eq!(
                server
                    .app
                    .world_mut()
                    .resource_mut::<EcologyState>()
                    .consume(1, 1, 0, &cfg),
                1
            );
        }
    }
    assert!(mixed);
    assert_eq!(terrain, 100);
    assert_eq!(frozen_food, Some(LifeState::Plant { biomass: 30 }));
    let dense = ChunkCoord::of(center);
    assert_eq!(complete[0].0, dense);
    assert_eq!(complete[1].0, ChunkCoord::of(neighbour));
    assert_eq!(complete[2].0, dense);
    let ids: BTreeSet<_> = snapshots[&complete[0].1].iter().copied().collect();
    assert_eq!(ids, (1..=2301).collect());
}

#[test]
fn last_grazer_crossing_a_chunk_edge_sends_empty_origin_and_occupied_destination() {
    use noumena_sim::run_tick;
    use noumena_world::{Chunk, MaterialRegistry};
    let mut server = Server::new(&config());
    let root = IVec3::new(32, 20, 5);
    let from = root - IVec3::X;
    install(&mut server, root, vec![animal(2, from)]);
    let world = server.app.world_mut();
    let floor = Tile::new(
        world
            .resource::<MaterialRegistry>()
            .index_of("noumena.base:grass")
            .unwrap(),
        Shape::Floor,
    );
    for at in [from, root] {
        let mut store = world.resource_mut::<ChunkStore>();
        store.insert_loaded(ChunkCoord::of(at), Chunk::Uniform(floor));
        store.settle(ChunkCoord::of(at));
    }
    server.send(ClientMessage::ViewRegion {
        min: from,
        max: root + IVec3::ONE,
    });
    server.update();
    for _ in 0..4 {
        assert!(run_tick(server.app.world_mut()));
    }
    assert_eq!(
        server.app.world().resource::<EcologyState>().animals()[&2].position,
        root
    );
    let result: BTreeMap<_, _> = server
        .update()
        .into_iter()
        .filter_map(|m| match m {
            ServerMessage::EcologyPage(p) => Some((
                p.coord,
                p.occupants.into_iter().map(|e| e.id).collect::<Vec<_>>(),
            )),
            _ => None,
        })
        .collect();
    assert!(result[&ChunkCoord::of(from)].is_empty());
    assert_eq!(result[&ChunkCoord::of(root)], [1, 2]);
}

#[test]
fn maximum_wire_page_stays_within_payload_limit() {
    use noumena_server::{EcologyPage, Inhabitant, LIFE_PAGE_SIZE};
    let record = Inhabitant {
        id: u64::MAX,
        tile: 1023,
        species: u32::MAX,
        appearance: u32::MAX,
        kind: LifeState::Plant { biomass: u16::MAX },
    };
    let message = ServerMessage::EcologyPage(EcologyPage {
        coord: ChunkCoord(IVec3::splat(i32::MAX)),
        level: i32::MAX,
        serial: u64::MAX,
        tick: u64::MAX,
        offset: 66_304,
        last: false,
        occupants: vec![record; LIFE_PAGE_SIZE],
    });
    let bytes = postcard::to_stdvec(&message).unwrap();
    assert_eq!(bytes.len(), noumena_server::MAX_LIFE_PAGE_BYTES);
    assert_eq!(
        postcard::from_bytes::<ServerMessage>(&bytes).unwrap(),
        message
    );
}
