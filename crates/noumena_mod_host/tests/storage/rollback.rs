use super::TestPackages;
use noumena_mod_host::storage::{ComponentStore, EventLog, Transaction};
use noumena_mod_sdk::{
    EntityId, FaultCode, HostError, Query,
    abi::{Command, Records},
    guest::EventQuery,
};

#[test]
fn multi_batch_read_your_writes_and_invalid_final_command_rolls_back_all() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let note = pkgs.cid("test.base:note");
    let tag = pkgs.cid("test.extra:tag");
    let ping = pkgs.eid("test.base:ping");

    let mut store = ComponentStore::new();
    let mut events = EventLog::new(10);

    let mut init = Transaction::new(10);
    let r0 = init
        .submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: note,
                payload: b"seed",
            }],
        )
        .unwrap();
    let e1 = r0.spawned[0];
    store.commit(init.validate(&store, &events, reg).unwrap(), &mut events);
    let baseline_fp = store.fingerprint();
    let baseline_bytes = store.session_bytes();

    let mut tx = Transaction::new(10);
    let r1 = tx
        .submit(
            &store,
            &events,
            reg,
            &[
                Command::Spawn {
                    component: note,
                    payload: b"born-1",
                },
                Command::Put {
                    entity: e1,
                    component: tag,
                    payload: b"attached",
                },
                Command::Event {
                    topic: ping,
                    payload: b"hello",
                },
            ],
        )
        .unwrap();
    let e2 = r1.spawned[0];
    assert_eq!(e2.get(), 2);

    assert!(store.get(note, e2).is_none());
    let batch = tx
        .query(
            &store,
            reg,
            Query {
                component: note,
                after: EntityId::START,
                limit: 10,
                due: None,
                bounds: None,
            },
        )
        .unwrap();
    let decoded: Vec<_> = Records::decode(&batch.bytes)
        .unwrap()
        .iter()
        .map(|r| (r.entity, r.payload.to_vec()))
        .collect();
    assert_eq!(
        decoded,
        vec![(e1, b"seed".to_vec()), (e2, b"born-1".to_vec())]
    );
    let staged_events = tx
        .events(
            &events,
            reg,
            EventQuery {
                tick: 10,
                topic: Some(ping),
                after: 0,
                limit: 10,
            },
        )
        .unwrap();
    assert_eq!(staged_events.len(), 1);
    assert_eq!(staged_events[0].payload, b"hello");

    tx.submit(
        &store,
        &events,
        reg,
        &[Command::Put {
            entity: e2,
            component: note,
            payload: b"born-1-updated",
        }],
    )
    .unwrap();
    let err = tx
        .submit(
            &store,
            &events,
            reg,
            &[Command::Despawn {
                entity: EntityId::new(999).unwrap(),
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::InvalidId);
    assert!(tx.validate(&store, &events, reg).is_err());

    assert_eq!(store.last_entity_id(), 1);
    assert_eq!(store.live_entity_count(), 1);
    assert_eq!(store.session_bytes(), baseline_bytes);
    assert_eq!(store.fingerprint(), baseline_fp);
    assert!(
        events
            .query(
                reg,
                EventQuery {
                    tick: 10,
                    topic: None,
                    after: 0,
                    limit: 10,
                }
            )
            .unwrap()
            .is_empty()
    );
}

/// An engine check sees each command in order, before the transaction's own checks, and its
/// refusal latches like any other fault.
#[test]
fn an_engine_check_sees_each_command_in_order_and_its_refusal_latches() {
    let pkgs = TestPackages::new();
    let (reg, note) = (pkgs.registry(), pkgs.cid("test.base:note"));
    let (store, events) = (ComponentStore::new(), EventLog::new(10));
    let spawn = Command::Spawn {
        component: note,
        payload: b"kept",
    };
    let refused = Command::Despawn {
        entity: EntityId::new(99).unwrap(),
    };
    let mut seen = Vec::new();
    let admit = |command: &Command<'_>| {
        seen.push(*command == refused);
        let unavailable = HostError::new(FaultCode::Unavailable, "not in this engine");
        if *command == refused {
            Err(unavailable)
        } else {
            Ok(())
        }
    };
    let mut tx = Transaction::new(10);
    let batch = [spawn, refused, spawn];
    let err = tx
        .submit_with(&store, &events, reg, &batch, admit)
        .unwrap_err();
    assert_eq!(
        err.code,
        FaultCode::Unavailable,
        "before the unknown-entity check"
    );
    assert_eq!(seen, [false, true], "in order, stopping at the refusal");
    let later = tx.submit(&store, &events, reg, &[spawn]).unwrap_err();
    assert_eq!(later.code, FaultCode::Unavailable);
}
