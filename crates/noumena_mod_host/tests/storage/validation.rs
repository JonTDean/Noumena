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

    // External native-backed entity participates in liveness and Despawn reclaims its quota.
    let ext_id = noumena_mod_sdk::EntityId::new(50).unwrap();
    let before_pkg = store.package_bytes("test.base");
    let before_sess = store.session_bytes();
    // Native accounting replaces earlier accounting and raises the last ID, never refusing.
    let animal = pkgs.cid("test.base:animal");
    store.set_native(reg, [animal]).expect("known");
    store.account_external(ext_id, animal, 7);
    store.account_external(ext_id, animal, 7);
    let overhead = noumena_mod_host::storage::RECORD_OVERHEAD_BYTES;
    assert_eq!(store.session_bytes(), before_sess + overhead + 7);
    assert_eq!(store.last_entity_id(), 50);
    store.account_external(ext_id, animal, 40);
    assert!(store.is_live(ext_id));
    assert_eq!(
        store.package_bytes("test.base"),
        before_pkg + noumena_mod_host::storage::RECORD_OVERHEAD_BYTES + 40
    );
    let mut despawn_ext = Transaction::new(2);
    despawn_ext
        .submit(&store, &events, reg, &[Command::Despawn { entity: ext_id }])
        .unwrap();
    let validated = despawn_ext.validate(&store, &events, reg).unwrap();
    assert_eq!(
        validated.despawned_entities().collect::<Vec<_>>(),
        vec![ext_id]
    );
    store.commit(validated, &mut events);
    assert!(!store.is_live(ext_id));
    assert_eq!(store.package_bytes("test.base"), before_pkg);
    assert_eq!(store.session_bytes(), before_sess);
}
