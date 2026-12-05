use super::TestPackages;
use noumena_mod_host::storage::{ComponentStore, EventLog};
use noumena_save::mods::{Event, Row};
use std::collections::BTreeSet;

#[test]
fn a_candidate_exposes_old_owned_rows_to_migration_then_requires_current_layout() {
    let packages = TestPackages::new();
    let registry = packages.registry();
    let component = packages.cid("test.base:note");
    let row = || Row {
        component: component.0,
        entity: 42,
        payload: vec![1; 65],
    };
    let make = || ComponentStore::with_last_id(50);
    assert!(
        make()
            .restore_rows(registry, vec![row()], &BTreeSet::new())
            .is_err()
    );
    let mut store = make();
    store
        .restore_rows(
            registry,
            vec![row()],
            &BTreeSet::from(["test.base".to_owned()]),
        )
        .unwrap();
    assert!(store.validate_restored(registry).is_err());
    assert_eq!(store.saved_rows(), vec![row()]);
    assert!(
        make()
            .restore_rows(
                registry,
                vec![row(), row()],
                &BTreeSet::from(["test.base".into()])
            )
            .is_err()
    );
}

#[test]
fn restored_retained_events_preserve_queries_and_sequence_order() {
    let packages = TestPackages::new();
    let registry = packages.registry();
    let topic = packages.eid("test.base:ping");
    let window = vec![
        (
            3,
            vec![Event {
                topic,
                payload: vec![1],
            }],
        ),
        (
            4,
            vec![Event {
                topic,
                payload: vec![2],
            }],
        ),
    ];
    let log = EventLog::restore(registry, 4, window.clone()).unwrap();
    assert_eq!(log.snapshot(), window);
    assert!(EventLog::restore(registry, 3, window).is_err());
}
