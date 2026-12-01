use super::{TestPackages, sample_plant};
use noumena_mod_host::storage::{ComponentStore, EventLog, Transaction};
use noumena_mod_sdk::{FaultCode, abi::Command};

#[test]
fn rejects_stale_despawned_ids_wrong_species_and_unauthorized_migrations() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let plant_cid = pkgs.cid("test.base:plant");
    let grazer_sid = pkgs.sid("test.base:grazer");
    let note = pkgs.cid("test.base:note");
    let tag = pkgs.cid("test.extra:tag");

    let mut store = ComponentStore::new();
    let mut events = EventLog::new(1);

    let mut bad_species = Transaction::new(1);
    let err = bad_species
        .submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: plant_cid,
                payload: &sample_plant(grazer_sid, 0, 10),
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::InvalidTransition);

    let mut seed = Transaction::new(1);
    let e1 = seed
        .submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: note,
                payload: b"v1",
            }],
        )
        .unwrap()
        .spawned[0];
    store.commit(seed.validate(&store, &events, reg).unwrap(), &mut events);

    let mut same_batch = Transaction::new(2);
    let err = same_batch
        .submit(
            &store,
            &events,
            reg,
            &[
                Command::Despawn { entity: e1 },
                Command::Put {
                    entity: e1,
                    component: note,
                    payload: b"resurrect",
                },
            ],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::InvalidId);

    let mut mig_bad = Transaction::new(2);
    let err = mig_bad
        .submit_migration(
            &store,
            &events,
            reg,
            "test.extra",
            &[Command::Put {
                entity: e1,
                component: note,
                payload: b"foreign",
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::ReadOnly);

    let mut mig_ok = Transaction::new(2);
    mig_ok
        .submit_migration(
            &store,
            &events,
            reg,
            "test.extra",
            &[Command::Put {
                entity: e1,
                component: tag,
                payload: b"migrated",
            }],
        )
        .unwrap();
    store.commit(mig_ok.validate(&store, &events, reg).unwrap(), &mut events);
    assert_eq!(store.get(tag, e1), Some(b"migrated".as_slice()));
}
