use super::*;
use noumena_mod_sdk::abi::Command;

#[test]
fn repeated_committed_pages_follow_writes_and_never_expose_another_transaction() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let note = pkgs.cid("test.base:note");
    let query = Query {
        component: note,
        after: EntityId::START,
        limit: 64,
        due: None,
        bounds: None,
    };
    let mut store = ComponentStore::new();
    let mut events = EventLog::new(1);
    let mut seed = Transaction::new(1);
    for value in 1..=65u8 {
        seed.submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: note,
                payload: &[value],
            }],
        )
        .unwrap();
    }
    store.commit(seed.validate(&store, &events, reg).unwrap(), &mut events);

    let page = |store: &ComponentStore, tx: &Transaction| {
        let batch = tx.query(store, reg, query).unwrap();
        let rows = Records::decode(&batch.bytes)
            .unwrap()
            .iter()
            .map(|r| (r.entity.get(), r.payload.to_vec()))
            .collect::<Vec<_>>();
        (rows, batch.next)
    };
    let committed = |store: &ComponentStore| page(store, &Transaction::new(1));
    let baseline = committed(&store);
    assert_eq!(baseline.1.unwrap().get(), 64);

    // A staged update to the cached page followed by a refused batch poisons only the
    // transaction. The committed cache must still return its original rows.
    let mut refused = Transaction::new(1);
    let held = EntityId::new(1).unwrap();
    refused
        .submit(
            &store,
            &events,
            reg,
            &[Command::Put {
                entity: held,
                component: note,
                payload: b"x",
            }],
        )
        .unwrap();
    assert_eq!(page(&store, &refused).0[0].1, b"x");
    assert!(
        refused
            .submit(
                &store,
                &events,
                reg,
                &[Command::Despawn {
                    entity: EntityId::new(1000).unwrap(),
                }]
            )
            .is_err()
    );
    assert!(refused.validate(&store, &events, reg).is_err());
    assert_eq!(committed(&store), baseline);
    let independent = store.clone();
    let first = EntityId::new(1).unwrap();
    for bytes in [&[99u8][..], &[97, 98]] {
        let before = committed(&store);
        let mut tx = Transaction::new(1);
        tx.submit(
            &store,
            &events,
            reg,
            &[Command::Put {
                entity: first,
                component: note,
                payload: bytes,
            }],
        )
        .unwrap();
        assert_eq!(page(&store, &tx).0[0].1, bytes);
        assert_eq!(committed(&store), before);
        store.commit(tx.validate(&store, &events, reg).unwrap(), &mut events);
        assert_eq!(committed(&store).0[0].1, bytes);
    }
    let mut tx = Transaction::new(1);
    tx.submit(&store, &events, reg, &[Command::Despawn { entity: first }])
        .unwrap();
    let expected = page(&store, &tx);
    assert_eq!(
        (expected.0[0].0, expected.0[63].0, expected.1),
        (2, 65, None)
    );
    store.commit(tx.validate(&store, &events, reg).unwrap(), &mut events);
    assert_eq!(committed(&store), expected);
    assert_eq!(committed(&independent), baseline);
}
