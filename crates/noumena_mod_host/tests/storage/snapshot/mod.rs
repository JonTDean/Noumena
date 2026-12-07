use super::TestPackages;
use noumena_mod_host::storage::{ComponentStore, EventLog, Transaction};
use noumena_mod_sdk::abi::Command;

#[test]
fn canonical_fingerprint_is_independent_of_history_and_unchanged_after_rollback() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let note = pkgs.cid("test.base:note");
    let tag = pkgs.cid("test.extra:tag");

    let mut store_a = ComponentStore::new();
    let mut events_a = EventLog::new(1);
    let mut tx_a = Transaction::new(1);
    let r = tx_a
        .submit(
            &store_a,
            &events_a,
            reg,
            &[
                Command::Spawn {
                    component: note,
                    payload: b"alpha",
                },
                Command::Spawn {
                    component: note,
                    payload: b"beta",
                },
            ],
        )
        .unwrap();
    tx_a.submit(
        &store_a,
        &events_a,
        reg,
        &[
            Command::Put {
                entity: r.spawned[1],
                component: tag,
                payload: b"two",
            },
            Command::Put {
                entity: r.spawned[0],
                component: tag,
                payload: b"one",
            },
        ],
    )
    .unwrap();
    store_a.commit(
        tx_a.validate(&store_a, &events_a, reg).unwrap(),
        &mut events_a,
    );

    let mut store_b = ComponentStore::new();
    let mut events_b = EventLog::new(1);
    let mut tx_b = Transaction::new(1);
    let rb = tx_b
        .submit(
            &store_b,
            &events_b,
            reg,
            &[
                Command::Spawn {
                    component: note,
                    payload: b"temp",
                },
                Command::Spawn {
                    component: note,
                    payload: b"beta",
                },
            ],
        )
        .unwrap();
    tx_b.submit(
        &store_b,
        &events_b,
        reg,
        &[
            Command::Put {
                entity: rb.spawned[0],
                component: note,
                payload: b"alpha",
            },
            Command::Put {
                entity: rb.spawned[0],
                component: tag,
                payload: b"one",
            },
            Command::Put {
                entity: rb.spawned[1],
                component: tag,
                payload: b"two",
            },
        ],
    )
    .unwrap();
    store_b.commit(
        tx_b.validate(&store_b, &events_b, reg).unwrap(),
        &mut events_b,
    );

    assert_eq!(store_a.fingerprint(), store_b.fingerprint());

    let fp = store_a.fingerprint();
    let mut aborted = Transaction::new(2);
    aborted
        .submit(
            &store_a,
            &events_a,
            reg,
            &[Command::Spawn {
                component: note,
                payload: b"discarded",
            }],
        )
        .unwrap();
    drop(aborted);
    assert_eq!(store_a.fingerprint(), fp);
}
mod restore;
