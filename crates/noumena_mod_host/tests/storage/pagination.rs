use super::{TestPackages, sample_plant};
use noumena_mod_host::storage::{ComponentStore, EventLog, Transaction};
use noumena_mod_sdk::{
    Bounds, Coord, EntityId, Query,
    abi::{Command, Records},
    schema::Plant,
};
use std::collections::BTreeSet;

#[test]
fn pagination_neither_misses_nor_repeats_preexisting_due_records_under_updates_deletes_and_births()
{
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let plant_cid = pkgs.cid("test.base:plant");
    let grass_sid = pkgs.sid("test.base:grass");

    let mut store = ComponentStore::new();
    let mut events = EventLog::new(50);

    let mut setup = Transaction::new(50);
    let mut expected_due = BTreeSet::new();
    for i in 0..12 {
        let due = if i % 3 == 2 { 90 } else { 50 };
        let r = setup
            .submit(
                &store,
                &events,
                reg,
                &[Command::Spawn {
                    component: plant_cid,
                    payload: &sample_plant(grass_sid, i, due),
                }],
            )
            .unwrap();
        if due <= 50 {
            expected_due.insert(r.spawned[0]);
        }
    }
    store.commit(setup.validate(&store, &events, reg).unwrap(), &mut events);
    assert_eq!(expected_due.len(), 8);

    let mut tx = Transaction::new(50);
    let mut cursor = EntityId::START;
    let mut visited = Vec::new();
    loop {
        let page = tx
            .query(
                &store,
                reg,
                Query {
                    component: plant_cid,
                    after: cursor,
                    limit: 3,
                    due: Some(50),
                    bounds: None,
                },
            )
            .unwrap();
        let records = Records::decode(&page.bytes).unwrap();
        let items: Vec<_> = records
            .iter()
            .map(|r| (r.entity, Plant::decode(r.payload).unwrap()))
            .collect();
        for (idx, (entity, mut plant)) in items.into_iter().enumerate() {
            visited.push(entity);
            if idx == 0 {
                tx.submit(&store, &events, reg, &[Command::Despawn { entity }])
                    .unwrap();
            } else {
                plant.next_update = 114;
                tx.submit(
                    &store,
                    &events,
                    reg,
                    &[
                        Command::Put {
                            entity,
                            component: plant_cid,
                            payload: &plant.encode(),
                        },
                        Command::Spawn {
                            component: plant_cid,
                            payload: &sample_plant(grass_sid, 100 + idx as i32, 114),
                        },
                    ],
                )
                .unwrap();
            }
        }
        match page.next {
            Some(next) => cursor = next,
            None => break,
        }
    }

    assert_eq!(visited.len(), expected_due.len());
    assert!(visited.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(visited.into_iter().collect::<BTreeSet<_>>(), expected_due);

    store.commit(tx.validate(&store, &events, reg).unwrap(), &mut events);
    let bounded = store
        .query(
            reg,
            Query {
                component: plant_cid,
                after: EntityId::START,
                limit: 20,
                due: None,
                bounds: Some(Bounds {
                    min: Coord { x: 100, y: 0, z: 0 },
                    max: Coord { x: 110, y: 2, z: 3 },
                }),
            },
        )
        .unwrap();
    assert_eq!(Records::decode(&bounded.bytes).unwrap().iter().count(), 5);
}

#[test]
fn sparse_due_index_path_visits_exact_due_subset_with_bounded_candidates() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let plant_cid = pkgs.cid("test.base:plant");
    let grass_sid = pkgs.sid("test.base:grass");

    let mut store = ComponentStore::new();
    let mut events = EventLog::new(10);
    let mut setup = Transaction::new(10);
    let mut due_ids = Vec::new();
    for i in 0..40 {
        let due = if matches!(i, 5 | 18 | 33) { 10 } else { 100 };
        let r = setup
            .submit(
                &store,
                &events,
                reg,
                &[Command::Spawn {
                    component: plant_cid,
                    payload: &sample_plant(grass_sid, i, due),
                }],
            )
            .unwrap();
        if due == 10 {
            due_ids.push(r.spawned[0]);
        }
    }
    store.commit(setup.validate(&store, &events, reg).unwrap(), &mut events);

    let tx = Transaction::new(10);
    let p1 = tx
        .query(
            &store,
            reg,
            Query {
                component: plant_cid,
                after: EntityId::START,
                limit: 2,
                due: Some(10),
                bounds: None,
            },
        )
        .unwrap();
    let r1: Vec<_> = Records::decode(&p1.bytes)
        .unwrap()
        .iter()
        .map(|r| r.entity)
        .collect();
    assert_eq!(r1, vec![due_ids[0], due_ids[1]]);
    assert_eq!(p1.next, Some(due_ids[1]));

    let p2 = tx
        .query(
            &store,
            reg,
            Query {
                component: plant_cid,
                after: p1.next.unwrap(),
                limit: 2,
                due: Some(10),
                bounds: None,
            },
        )
        .unwrap();
    let r2: Vec<_> = Records::decode(&p2.bytes)
        .unwrap()
        .iter()
        .map(|r| r.entity)
        .collect();
    assert_eq!(r2, vec![due_ids[2]]);
    assert_eq!(p2.next, None);
}
#[path = "pagination/cache.rs"]
mod cache;
